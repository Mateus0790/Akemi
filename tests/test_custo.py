"""Teto de custo do cérebro, defaults de presença e token do Docker."""

import json

import httpx
import pytest

from akemi.brain.cost import CostLimitError, CostTracker, MeteredProvider, estimate_tokens
from akemi.brain.providers import AnthropicProvider, EchoProvider, Message, OpenAICompatibleProvider
from akemi.brain.providers.base import LLMProvider, TokenUsage
from akemi.core.config import Settings
from akemi.net.server import validate_token

MSGS = [Message("system", "sys"), Message("user", "oi")]


class FakeProvider(LLMProvider):
    """Provedor falso que informa usage de verdade."""

    name = "falso"

    def __init__(self, usage=None):
        self.usage = usage
        self.calls = 0

    async def complete(
        self, messages, *, model, max_tokens=300, temperature=0.8, json_mode=False, origin="desconhecida"
    ):
        self.calls += 1
        self.last_usage = self.usage
        return "resposta"

    async def stream(self, messages, *, model, max_tokens=300, temperature=0.8, origin="desconhecida"):
        self.calls += 1
        self.last_usage = self.usage
        yield "res"
        yield "posta"


# ------------------------------------------------------------ registro
@pytest.mark.asyncio
async def test_usage_real_is_recorded_by_origin():
    tracker = CostTracker()
    p = MeteredProvider(FakeProvider(TokenUsage(100, 50)), tracker)
    assert await p.complete(MSGS, model="m", origin="dono") == "resposta"
    assert await p.complete(MSGS, model="m", origin="live") == "resposta"
    st = tracker.status()
    assert st["total"]["tokens_total"] == 300
    assert st["total"]["tokens_estimados"] == 0
    assert st["por_origem"]["dono"]["tokens_total"] == 150
    assert st["por_origem"]["live"]["chamadas"] == 1
    assert st["por_provedor"]["falso"]["tokens_total"] == 300
    assert st["fracao_do_teto"] is None  # sem teto: só registra


@pytest.mark.asyncio
async def test_without_usage_it_records_marked_estimate():
    tracker = CostTracker()
    p = MeteredProvider(FakeProvider(usage=None), tracker)
    await p.complete([Message("user", "x" * 400)], model="m", origin="ocioso")
    st = tracker.status()
    assert st["total"]["tokens_estimados"] == st["total"]["tokens_total"] > 100
    assert estimate_tokens([Message("user", "x" * 400)]).estimated is True


@pytest.mark.asyncio
async def test_stream_usage_is_recorded():
    tracker = CostTracker()
    p = MeteredProvider(FakeProvider(TokenUsage(10, 5)), tracker)
    assert "".join([c async for c in p.stream(MSGS, model="m", origin="dono")]) == "resposta"
    assert tracker.status()["total"]["tokens_total"] == 15


def test_cost_math_with_prices():
    tracker = CostTracker(input_price_per_1m=0.50, output_price_per_1m=1.50)
    tracker.record(origin="dono", provider="x", model="m", usage=TokenUsage(1_000_000, 1_000_000))
    assert tracker.status()["total"]["custo"] == pytest.approx(2.00)


def test_record_persists_and_reloads_same_day(tmp_path):
    path = tmp_path / "custo-llm.json"
    tracker = CostTracker(daily_token_limit=1000, path=path)
    tracker.record(origin="dono", provider="x", model="m", usage=TokenUsage(80, 20))
    again = CostTracker(daily_token_limit=1000, path=path)
    assert again.status()["total"]["tokens_total"] == 100
    assert again.fraction() == pytest.approx(0.1)
    # Outro dia no arquivo: começa do zero.
    data = json.loads(path.read_text(encoding="utf-8"))
    data["dia"] = "2000-01-01"
    path.write_text(json.dumps(data), encoding="utf-8")
    assert CostTracker(path=path).status()["total"]["tokens_total"] == 0


# ------------------------------------------------------------ degradação
@pytest.mark.asyncio
async def test_cap_cuts_low_origins_first_and_owner_last():
    tracker = CostTracker(daily_token_limit=1000)
    fake = FakeProvider(TokenUsage(100, 0))
    p = MeteredProvider(fake, tracker)

    tracker.record(origin="dono", provider="x", model="m", usage=TokenUsage(790, 0))
    await p.complete(MSGS, model="m", origin="live")  # 79%: ainda pode
    # Agora 89%: live/ocioso/iniciativa param, dono continua.
    with pytest.raises(CostLimitError):
        await p.complete(MSGS, model="m", origin="live")
    with pytest.raises(CostLimitError):
        await p.complete(MSGS, model="m", origin="ocioso")
    with pytest.raises(CostLimitError):
        await p.complete(MSGS, model="m", origin="iniciativa")
    await p.complete(MSGS, model="m", origin="secretaria")  # 89% < 95%
    await p.complete(MSGS, model="m", origin="dono")  # 99%: dono ainda fala
    # Passou de 100%: até o dono para, com erro claro e sem chamar o provedor.
    calls = fake.calls
    with pytest.raises(CostLimitError, match="teto diário"):
        await p.complete(MSGS, model="m", origin="dono")
    assert fake.calls == calls


@pytest.mark.asyncio
async def test_cost_cap_also_degrades():
    tracker = CostTracker(daily_cost_limit=1.0, input_price_per_1m=1.0, output_price_per_1m=1.0)
    p = MeteredProvider(FakeProvider(TokenUsage(900_000, 0)), tracker)
    await p.complete(MSGS, model="m", origin="dono")  # custo 0.90 = 90% do teto
    with pytest.raises(CostLimitError):
        await p.complete(MSGS, model="m", origin="live")
    await p.complete(MSGS, model="m", origin="dono")


@pytest.mark.asyncio
async def test_no_cap_preserves_behavior():
    tracker = CostTracker()
    p = MeteredProvider(EchoProvider(), tracker)
    for _ in range(5):
        assert await p.complete(MSGS, model="m", origin="live")
    assert tracker.status()["total"]["chamadas"] == 5


# ------------------------------------------------------------ usage dos provedores
def _client(handler, base="https://x/v1"):
    return httpx.AsyncClient(base_url=base, transport=httpx.MockTransport(handler))


@pytest.mark.asyncio
async def test_openai_provider_reads_usage():
    def handler(req):
        return httpx.Response(
            200,
            json={
                "choices": [{"message": {"content": "oi"}}],
                "usage": {"prompt_tokens": 11, "completion_tokens": 7, "total_tokens": 18},
            },
        )

    p = OpenAICompatibleProvider("https://x/v1", client=_client(handler))
    await p.complete(MSGS, model="m")
    assert (p.last_usage.input_tokens, p.last_usage.output_tokens) == (11, 7)
    assert p.last_usage.estimated is False


@pytest.mark.asyncio
async def test_openai_stream_reads_usage_and_retries_without_stream_options():
    seen = []

    def handler(req):
        body = json.loads(req.content)
        seen.append(body)
        if "stream_options" in body:
            return httpx.Response(400, json={"error": "unsupported"})
        sse = (
            'data: {"choices": [{"delta": {"content": "Oi"}}]}\n\n'
            'data: {"choices": [], "usage": {"prompt_tokens": 3, "completion_tokens": 1}}\n\n'
            "data: [DONE]\n\n"
        )
        return httpx.Response(200, text=sse)

    p = OpenAICompatibleProvider("https://x/v1", client=_client(handler))
    assert "".join([c async for c in p.stream(MSGS, model="m")]) == "Oi"
    assert len(seen) == 2  # tentou com usage, provedor recusou, tentou sem
    assert (p.last_usage.input_tokens, p.last_usage.output_tokens) == (3, 1)


@pytest.mark.asyncio
async def test_anthropic_provider_reads_usage():
    def handler(req):
        return httpx.Response(
            200,
            json={
                "content": [{"type": "text", "text": "oi"}],
                "usage": {"input_tokens": 20, "output_tokens": 4},
            },
        )

    p = AnthropicProvider("k", client=_client(handler, "https://a/v1"))
    await p.complete(MSGS, model="claude")
    assert (p.last_usage.input_tokens, p.last_usage.output_tokens) == (20, 4)


# ------------------------------------------------------------ defaults e Docker
def test_presence_defaults_are_opt_in():
    s = Settings(_env_file=None)
    assert s.initiative_enabled is False
    assert s.self_improve_autonomous is False
    assert s.self_improve_interval_s == 0
    # Percepção segue opt-in explícito, como já era.
    assert s.mic_enabled is False
    assert s.screen_enabled is False
    assert s.system_audio_enabled is False
    assert s.avatar_enabled is False
    # Sem teto por padrão: comportamento atual preservado, uso registrado.
    assert s.llm_daily_token_limit == 0 and s.llm_daily_cost_limit == 0


def test_docker_placeholder_token_is_refused():
    assert "exemplo" in validate_token("TROQUE-por-um-segredo-longo")
    assert "exemplo" in validate_token("troque-qualquer-coisa-bem-longa")
    assert validate_token("curto") != ""
    assert validate_token("") != ""
    assert validate_token("um-segredo-de-verdade-bem-longo") == ""


def test_compose_healthcheck_does_not_need_curl():
    from pathlib import Path

    compose = (Path(__file__).parent.parent / "docker-compose.yml").read_text(encoding="utf-8")
    assert "curl" not in compose.split("healthcheck:")[1].split("environment:")[0]
    assert "urllib.request" in compose
