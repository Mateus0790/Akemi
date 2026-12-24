"""Reporte opcional de bugs: opt-in, preview, limpeza e anti-duplicata."""

from __future__ import annotations

import httpx
import pytest

from akemi.bug_report import BugReportError, BugReporter, sanitize
from akemi.core.config import Settings
from akemi.core.orchestrator import Akemi
from akemi.painel import FEATURE_BY_KEY

PLANTED = "segredo-plantado-1234567890"


def _boom(message: str = "quebrou feio") -> RuntimeError:
    try:
        raise RuntimeError(message)
    except RuntimeError as exc:
        return exc


def test_desligado_por_padrao_e_nao_monta_relatorio(tmp_path):
    assert Settings(_env_file=None).bug_report_enabled is False
    reporter = BugReporter(enabled=False, data_dir=tmp_path)
    with pytest.raises(BugReportError, match="desligado"):
        reporter.prepare(error=_boom())


def test_painel_expoe_opt_in_com_explicacao():
    feature = FEATURE_BY_KEY["bug_report_enabled"]
    assert feature.live is True
    assert "Nada sai sem você aprovar" in feature.description


def test_segredo_plantado_nunca_aparece_no_relatorio(tmp_path):
    reporter = BugReporter(enabled=True, data_dir=tmp_path, secrets=[PLANTED])
    report = reporter.prepare(
        error=_boom(
            f"falhou com {PLANTED} em C:\\Users\\mateus\\projeto, "
            "Authorization: Bearer abcdefgh12345678, chave sk-1234567890abcdefghij, "
            "email dono@exemplo.com, CPF 123.456.789-09"
        ),
        context=f"token={PLANTED} e /home/mateus/dados",
        steps="abrir e esperar",
    )
    text = report.title + report.body + report.preview()
    assert PLANTED not in text
    assert "abcdefgh12345678" not in text
    assert "sk-1234567890" not in text
    assert "dono@exemplo.com" not in text
    assert "123.456.789-09" not in text
    assert "Users\\mateus" not in text
    assert "/home/mateus" not in text
    assert "[removido]" in text


def test_sanitize_remove_padroes_conhecidos():
    dirty = (
        "ghp_1234567890abcdefghijklmnopqrstuv github_pat_1234567890abcdefghij "
        "https://user:senha123@exemplo.com/x?token=abc123456 "
        "API_KEY=valor-secreto-123 +55 71 99999-8888"
    )
    clean = sanitize(dirty)
    for leaked in ("ghp_", "github_pat_", "senha123", "abc123456", "valor-secreto", "99999-8888"):
        assert leaked not in clean


@pytest.mark.asyncio
async def test_nada_sai_sem_preview_aprovado(tmp_path):
    calls = []

    def handler(request: httpx.Request) -> httpx.Response:
        calls.append(request)
        return httpx.Response(201, json={"html_url": "https://github.com/x/y/issues/1"})

    reporter = BugReporter(
        enabled=True,
        data_dir=tmp_path,
        token="token-do-usuario",
        http=httpx.AsyncClient(transport=httpx.MockTransport(handler)),
    )
    report = reporter.prepare(error=_boom())
    with pytest.raises(BugReportError, match="preview aprovado"):
        await reporter.approve_and_send(report, approved=False)
    assert calls == []


@pytest.mark.asyncio
async def test_sem_token_gera_link_e_texto_copiavel(tmp_path):
    reporter = BugReporter(enabled=True, data_dir=tmp_path)
    report = reporter.prepare(error=_boom("erro sem token"))
    result = await reporter.approve_and_send(report, approved=True)
    assert result.status == "link"
    assert result.url.startswith("https://github.com/Mateus0790/Akemi/issues/new?title=")
    assert "erro sem token" in result.copyable


@pytest.mark.asyncio
async def test_com_token_cria_issue_via_api_mockada(tmp_path):
    seen = {}

    def handler(request: httpx.Request) -> httpx.Response:
        seen["url"] = str(request.url)
        seen["auth"] = request.headers.get("authorization", "")
        seen["body"] = request.content.decode()
        return httpx.Response(201, json={"html_url": "https://github.com/Mateus0790/Akemi/issues/99"})

    reporter = BugReporter(
        enabled=True,
        data_dir=tmp_path,
        token="token-do-usuario-xyz",
        secrets=[PLANTED],
        http=httpx.AsyncClient(transport=httpx.MockTransport(handler)),
    )
    report = reporter.prepare(error=_boom(f"quebrou com token-do-usuario-xyz e {PLANTED}"))
    result = await reporter.approve_and_send(report, approved=True)
    assert result.status == "enviado"
    assert result.url.endswith("/issues/99")
    assert seen["url"] == "https://api.github.com/repos/Mateus0790/Akemi/issues"
    assert seen["auth"] == "Bearer token-do-usuario-xyz"
    # O token vai no cabeçalho, nunca no corpo da issue.
    assert "token-do-usuario-xyz" not in seen["body"]
    assert PLANTED not in seen["body"]


@pytest.mark.asyncio
async def test_texto_editado_passa_pela_limpeza_de_novo(tmp_path):
    reporter = BugReporter(enabled=True, data_dir=tmp_path, secrets=[PLANTED])
    report = reporter.prepare(error=_boom())
    result = await reporter.approve_and_send(
        report,
        approved=True,
        edited_title=f"[bug] com {PLANTED}",
        edited_body=f"contexto editado com {PLANTED} e dono@exemplo.com",
    )
    assert PLANTED not in result.copyable
    assert "dono@exemplo.com" not in result.copyable
    assert PLANTED not in result.url


@pytest.mark.asyncio
async def test_link_nao_conta_como_reportado(tmp_path):
    # Review do Codex no PR #42: link pré-preenchido pode nunca ser aberto,
    # então não pode bloquear o mesmo bug como duplicado.
    reporter = BugReporter(enabled=True, data_dir=tmp_path)
    first = reporter.prepare(error=_boom("mesmo erro 123"))
    assert (await reporter.approve_and_send(first, approved=True)).status == "link"

    second = reporter.prepare(error=_boom("mesmo erro 987"))
    assert second.signature == first.signature
    assert reporter.duplicate_notice(second) == ""
    assert (await reporter.approve_and_send(second, approved=True)).status == "link"


@pytest.mark.asyncio
async def test_anti_duplicata_depois_de_enviado_e_forcar_reenvia(tmp_path):
    calls = []

    def handler(request: httpx.Request) -> httpx.Response:
        calls.append(request)
        return httpx.Response(201, json={"html_url": "https://github.com/x/y/issues/1"})

    reporter = BugReporter(
        enabled=True,
        data_dir=tmp_path,
        token="token-do-usuario-xyz",
        http=httpx.AsyncClient(transport=httpx.MockTransport(handler)),
    )
    first = reporter.prepare(error=_boom("mesmo erro 123"))
    assert (await reporter.approve_and_send(first, approved=True)).status == "enviado"

    # Mesmo bug (número diferente na mensagem) = mesma assinatura.
    second = reporter.prepare(error=_boom("mesmo erro 987"))
    assert second.signature == first.signature
    assert "já foi reportado" in reporter.duplicate_notice(second)
    assert (await reporter.approve_and_send(second, approved=True)).status == "duplicado"
    assert (await reporter.approve_and_send(second, approved=True, force=True)).status == "enviado"
    assert len(calls) == 2


def test_sanitize_remove_cpf_compacto_e_cartao_15_digitos():
    clean = sanitize("cpf 12345678909 amex 378282246310005 visa 4111 1111 1111 1111 fim")
    assert "12345678909" not in clean
    assert "378282246310005" not in clean
    assert "4111" not in clean


@pytest.mark.asyncio
async def test_falha_ao_registrar_nao_desfaz_envio(tmp_path, monkeypatch):
    def handler(request: httpx.Request) -> httpx.Response:
        return httpx.Response(201, json={"html_url": "https://github.com/x/y/issues/7"})

    reporter = BugReporter(
        enabled=True,
        data_dir=tmp_path,
        token="token-do-usuario-xyz",
        http=httpx.AsyncClient(transport=httpx.MockTransport(handler)),
    )

    def boom(*args, **kwargs):
        raise OSError("disco cheio")

    monkeypatch.setattr(reporter, "_record", boom)
    report = reporter.prepare(error=_boom("enviou mas nao registrou"))
    result = await reporter.approve_and_send(report, approved=True)
    assert result.status == "enviado"
    assert result.url.endswith("/issues/7")


@pytest.mark.asyncio
async def test_enviar_exige_preview_visto(tmp_path):
    akemi = _akemi(tmp_path, bug_report_enabled=True)
    akemi.note_bug(_boom("quebrou sozinho"), context="console")
    assert akemi.pending_bug_report is not None
    with pytest.raises(ValueError, match="preview"):
        await akemi.approve_pending_bug_report()
    akemi.prepare_bug_report()  # agora a pessoa viu
    result = await akemi.approve_pending_bug_report()
    assert result.status == "link"
    assert akemi.pending_bug_report is None


@pytest.mark.asyncio
async def test_descricao_do_bug_e_erro_novo(tmp_path):
    akemi = _akemi(tmp_path, bug_report_enabled=True)
    akemi.note_bug(_boom("erro antigo guardado"), context="console")
    akemi.discard_pending_bug_report()
    report = akemi.prepare_bug_report("o avatar sumiu ao abrir")
    assert "avatar sumiu" in report.title + report.body
    assert "erro antigo guardado" not in report.title + report.body


def test_autoalteracao_marcada_com_diff_sanitizado(tmp_path):
    reporter = BugReporter(enabled=True, data_dir=tmp_path, secrets=[PLANTED])
    report = reporter.prepare(
        error=_boom("quebrou depois de mudar"),
        self_change=True,
        self_change_summary="Arquivos envolvidos: akemi/brain/mind.py",
        self_change_diff=f"- chave = '{PLANTED}'\n+ chave = ''",
    )
    assert report.self_change is True
    assert "autoalteração" in report.body
    assert "akemi/brain/mind.py" in report.body
    assert PLANTED not in report.body


def test_descartar_nao_registra_como_reportado(tmp_path):
    reporter = BugReporter(enabled=True, data_dir=tmp_path)
    report = reporter.prepare(error=_boom())
    assert reporter.discard(report).status == "descartado"
    assert reporter.already_reported(report.signature) is None


def _akemi(tmp_path, **overrides) -> Akemi:
    settings = Settings(
        _env_file=None,
        brain_provider="echo",
        data_dir=tmp_path,
        idle_think_interval_s=0,
        **overrides,
    )
    return Akemi(settings, persist=False, desktop_actions=False)


@pytest.mark.asyncio
async def test_orquestrador_desligado_nao_prepara_nem_envia(tmp_path):
    akemi = _akemi(tmp_path)
    assert akemi.note_bug(_boom(), context="teste") is None
    assert akemi.pending_bug_report is None
    with pytest.raises(BugReportError, match="desligado"):
        akemi.prepare_bug_report()


@pytest.mark.asyncio
async def test_orquestrador_preview_editar_aprovar_e_descartar(tmp_path):
    # PLANTED entra como chave conhecida das configurações: a limpeza do
    # orquestrador precisa removê-lo mesmo no contexto editado.
    akemi = _akemi(tmp_path, bug_report_enabled=True, nvidia_api_key=PLANTED)
    report = akemi.note_bug(_boom("erro do orquestrador"), context="console")
    assert report is not None
    assert akemi.pending_bug_report is report

    edited = akemi.edit_pending_bug_report(f"contexto novo com {PLANTED}")
    assert "contexto novo" in edited.body
    assert PLANTED not in edited.body

    result = await akemi.approve_pending_bug_report()
    assert result.status == "link"  # sem token: link, nada enviado por ela
    assert akemi.pending_bug_report is None

    akemi.note_bug(_boom("outro erro"), context="console")
    assert akemi.discard_pending_bug_report().status == "descartado"
    assert akemi.pending_bug_report is None


@pytest.mark.asyncio
async def test_painel_desliga_na_hora_e_descarta_preview(tmp_path):
    akemi = _akemi(tmp_path, bug_report_enabled=True)
    akemi.note_bug(_boom(), context="console")
    assert akemi.pending_bug_report is not None
    await akemi.apply_panel({"bug_report_enabled": False})
    assert akemi.bug_reporter.enabled is False
    assert akemi.pending_bug_report is None
