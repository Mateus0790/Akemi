"""Teto de custo do cérebro: contar uso por origem e degradar com elegância.

A tese da Akemi é anti-monopólio: API paga é escolha legítima do dono, mas
descobrir o custo pelo extrato não é. Este módulo registra cada chamada ao
modelo (tokens reais quando o provedor informa ``usage``; estimativa marcada
como estimativa quando não informa), soma por origem e, se o dono configurou
um teto diário, corta primeiro o que é dispensável:

- a partir de 80% do teto: live, pensamento ocioso, iniciativa e bastidores
  (consolidação, vida, autoevolução, triagem, visão) param de chamar o modelo;
- a partir de 95%: conversas de terceiros (convidado, chamada, secretária,
  arquivos, oficina) também param;
- a conversa direta do dono é a última: só para em 100%.

Sem teto configurado (padrão), nada muda no comportamento — o uso só fica
registrado e visível no status/log, sem expor chave nenhuma.

Correção no Python existente (necessário): o cérebro atual é Python; o
módulo novo segue a fronteira atual e pode migrar com o núcleo Rust.
"""

from __future__ import annotations

import contextvars
import json
import math
import threading
from contextlib import contextmanager
from dataclasses import dataclass, field
from datetime import date
from pathlib import Path
from typing import AsyncIterator

import structlog

from .providers.base import LLMProvider, Message, ProviderError, TokenUsage

logger = structlog.get_logger()

# Origens dispensáveis: cortam primeiro quando o teto aperta.
LOW_ORIGINS = {
    "live",
    "ocioso",
    "iniciativa",
    "consolidacao",
    "vida",
    "autoevolucao",
    "triagem",
    "visao",
    "percepcao",
    "sentimento",
    "bastidores",
}
# Origens do dono: cortam por último, só no teto cheio.
OWNER_ORIGINS = {"dono", "owner", "owner.message"}
LOW_CUT = 0.80
MEDIUM_CUT = 0.95

# A origem viaja por contextvar, não pela assinatura do provedor: provedor de
# terceiro (plugin) não quebra por causa do contador de custo.
_ORIGIN: contextvars.ContextVar[str] = contextvars.ContextVar("akemi_llm_origin", default="desconhecida")


@contextmanager
def origem(name: str):
    """Marca a origem das chamadas ao modelo dentro do bloco."""
    token = _ORIGIN.set(name)
    try:
        yield
    finally:
        _ORIGIN.reset(token)


class CostLimitError(ProviderError):
    """O teto diário configurado pelo dono barrou esta chamada."""

    def __init__(self, origin: str, fraction: float) -> None:
        self.origin = origin
        self.fraction = fraction
        super().__init__(
            f"teto diário de custo atingido para '{origin}' " f"({fraction:.0%} do teto usado); chamada não feita"
        )


def estimate_tokens(messages: list[Message], output: str = "") -> TokenUsage:
    """Estimativa grosseira (~4 caracteres/token; imagem conta como ~1k).

    Só entra quando o provedor não informa ``usage`` — e fica marcada como
    estimativa no registro, nunca disfarçada de número real.
    """
    chars = sum(len(m.content) for m in messages)
    images = sum(len(m.images) for m in messages)
    return TokenUsage(
        input_tokens=math.ceil(chars / 4) + images * 1000,
        output_tokens=math.ceil(len(output) / 4),
        estimated=True,
    )


@dataclass
class _Bucket:
    calls: int = 0
    input_tokens: int = 0
    output_tokens: int = 0
    estimated_tokens: int = 0
    cost: float = 0.0

    def add(self, usage: TokenUsage, cost: float) -> None:
        self.calls += 1
        self.input_tokens += usage.input_tokens
        self.output_tokens += usage.output_tokens
        if usage.estimated:
            self.estimated_tokens += usage.total
        self.cost += cost

    def to_dict(self) -> dict:
        return {
            "chamadas": self.calls,
            "tokens_entrada": self.input_tokens,
            "tokens_saida": self.output_tokens,
            "tokens_total": self.input_tokens + self.output_tokens,
            "tokens_estimados": self.estimated_tokens,
            "custo": round(self.cost, 6),
        }


@dataclass
class CostTracker:
    """Uso do dia, por origem e por provedor, com teto opcional do dono."""

    daily_token_limit: int = 0  # 0 = sem teto (só registra)
    daily_cost_limit: float = 0.0  # na moeda dos preços abaixo; 0 = sem teto
    input_price_per_1m: float = 0.0
    output_price_per_1m: float = 0.0
    path: Path | None = None  # persiste o dia (sobrevive a reiniciar)
    _day: str = field(default_factory=lambda: date.today().isoformat())
    _total: _Bucket = field(default_factory=_Bucket)
    _by_origin: dict[str, _Bucket] = field(default_factory=dict)
    _by_provider: dict[str, _Bucket] = field(default_factory=dict)
    _lock: threading.RLock = field(default_factory=threading.RLock)

    def __post_init__(self) -> None:
        self._load()

    # ------------------------------------------------------------ teto
    def fraction(self) -> float:
        """Quanto do teto já foi usado (0 sem teto configurado)."""
        parts = []
        if self.daily_token_limit > 0:
            parts.append(self._total.input_tokens + self._total.output_tokens)
            parts[-1] /= self.daily_token_limit
        if self.daily_cost_limit > 0:
            parts.append(self._total.cost / self.daily_cost_limit)
        return max(parts) if parts else 0.0

    def check(self, origin: str) -> None:
        """Barra a chamada se a origem já passou do seu corte do teto."""
        self._roll_day()
        frac = self.fraction()
        if frac <= 0:
            return
        cut = 1.0 if origin in OWNER_ORIGINS else LOW_CUT if origin in LOW_ORIGINS else MEDIUM_CUT
        if frac >= cut:
            logger.warning("llm cost cap blocked call", origin=origin, fraction=round(frac, 3))
            raise CostLimitError(origin, frac)

    # ------------------------------------------------------------ registro
    def record(self, *, origin: str, provider: str, model: str, usage: TokenUsage) -> None:
        self._roll_day()
        cost = (
            usage.input_tokens * self.input_price_per_1m + usage.output_tokens * self.output_price_per_1m
        ) / 1_000_000
        with self._lock:
            self._total.add(usage, cost)
            self._by_origin.setdefault(origin, _Bucket()).add(usage, cost)
            self._by_provider.setdefault(provider, _Bucket()).add(usage, cost)
            self._save()
        logger.info(
            "llm usage",
            origin=origin,
            provider=provider,
            model=model,
            input_tokens=usage.input_tokens,
            output_tokens=usage.output_tokens,
            estimated=usage.estimated,
            cost=round(cost, 6),
            day_tokens=self._total.input_tokens + self._total.output_tokens,
            cap_fraction=round(self.fraction(), 3) if self.fraction() else None,
        )

    def status(self) -> dict:
        self._roll_day()
        return {
            "dia": self._day,
            "teto_tokens_dia": self.daily_token_limit or None,
            "teto_custo_dia": self.daily_cost_limit or None,
            "fracao_do_teto": round(self.fraction(), 4) if self.fraction() else None,
            "total": self._total.to_dict(),
            "por_origem": {k: v.to_dict() for k, v in sorted(self._by_origin.items())},
            "por_provedor": {k: v.to_dict() for k, v in sorted(self._by_provider.items())},
        }

    def describe(self) -> str:
        st = self.status()
        total = st["total"]
        line = f"  custo do cérebro hoje: {total['tokens_total']} tokens em " f"{total['chamadas']} chamada(s)"
        if total["tokens_estimados"]:
            line += f" ({total['tokens_estimados']} estimados, provedor sem usage)"
        if self.input_price_per_1m or self.output_price_per_1m:
            line += f", custo {total['custo']:.4f}"
        if st["fracao_do_teto"] is not None:
            line += f" — {st['fracao_do_teto']:.0%} do teto diário"
        return line

    # ------------------------------------------------------------ persistência
    def _roll_day(self) -> None:
        today = date.today().isoformat()
        if today != self._day:
            with self._lock:
                self._day = today
                self._total = _Bucket()
                self._by_origin = {}
                self._by_provider = {}
                self._save()

    def _load(self) -> None:
        if self.path is None or not self.path.exists():
            return
        try:
            data = json.loads(self.path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return
        if data.get("dia") != self._day:
            return  # outro dia: começa do zero

        def bucket(raw: dict) -> _Bucket:
            return _Bucket(
                calls=int(raw.get("chamadas", 0)),
                input_tokens=int(raw.get("tokens_entrada", 0)),
                output_tokens=int(raw.get("tokens_saida", 0)),
                estimated_tokens=int(raw.get("tokens_estimados", 0)),
                cost=float(raw.get("custo", 0.0)),
            )

        self._total = bucket(data.get("total") or {})
        self._by_origin = {k: bucket(v) for k, v in (data.get("por_origem") or {}).items()}
        self._by_provider = {k: bucket(v) for k, v in (data.get("por_provedor") or {}).items()}

    def _save(self) -> None:
        if self.path is None:
            return
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            tmp = self.path.with_suffix(".tmp")
            tmp.write_text(json.dumps(self.status(), ensure_ascii=False, indent=1), encoding="utf-8")
            tmp.replace(self.path)
        except OSError:
            logger.exception("could not save llm cost record")


# Um contador por pasta de dados: cérebro, visão e oficina somam no mesmo teto.
_TRACKERS: dict[str, CostTracker] = {}


def tracker_for(settings, *, persist: bool = True) -> CostTracker:
    key = str(Path(settings.data_dir).expanduser())
    tracker = _TRACKERS.get(key)
    if tracker is None:
        tracker = CostTracker(path=Path(settings.data_dir) / "custo-llm.json" if persist else None)
        _TRACKERS[key] = tracker
    # Configuração vigente vale (painel/.env podem ter mudado entre construções).
    tracker.daily_token_limit = int(getattr(settings, "llm_daily_token_limit", 0) or 0)
    tracker.daily_cost_limit = float(getattr(settings, "llm_daily_cost_limit", 0.0) or 0.0)
    tracker.input_price_per_1m = float(getattr(settings, "llm_input_price_per_1m", 0.0) or 0.0)
    tracker.output_price_per_1m = float(getattr(settings, "llm_output_price_per_1m", 0.0) or 0.0)
    if persist and tracker.path is None:
        tracker.path = Path(settings.data_dir) / "custo-llm.json"
        tracker._load()
    return tracker


class MeteredProvider(LLMProvider):
    """Envolve um provedor: checa o teto antes, registra o uso depois."""

    def __init__(self, inner: LLMProvider, tracker: CostTracker) -> None:
        self.inner = inner
        self.tracker = tracker
        self.name = inner.name

    def _usage(self, messages: list[Message], output: str) -> TokenUsage:
        usage = getattr(self.inner, "last_usage", None)
        self.inner.last_usage = None
        return usage if usage is not None else estimate_tokens(messages, output)

    async def complete(self, messages, *, model, max_tokens=300, temperature=0.8, json_mode=False, origin=None):
        origin = origin or _ORIGIN.get()
        self.tracker.check(origin)
        self.inner.last_usage = None
        out = await self.inner.complete(
            messages,
            model=model,
            max_tokens=max_tokens,
            temperature=temperature,
            json_mode=json_mode,
        )
        self.tracker.record(origin=origin, provider=self.name, model=model, usage=self._usage(messages, out))
        return out

    async def stream(self, messages, *, model, max_tokens=300, temperature=0.8, origin=None) -> AsyncIterator[str]:
        origin = origin or _ORIGIN.get()
        self.tracker.check(origin)
        self.inner.last_usage = None
        parts: list[str] = []
        try:
            async for chunk in self.inner.stream(
                messages,
                model=model,
                max_tokens=max_tokens,
                temperature=temperature,
            ):
                parts.append(chunk)
                yield chunk
        finally:
            if parts or getattr(self.inner, "last_usage", None) is not None:
                self.tracker.record(
                    origin=origin, provider=self.name, model=model, usage=self._usage(messages, "".join(parts))
                )

    async def aclose(self) -> None:
        await self.inner.aclose()
