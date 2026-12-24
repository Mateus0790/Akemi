"""Reporte opcional de bugs como issue no repositório original da Akemi.

Regras que este módulo não quebra (docs/REPORTE_BUGS.md):

- Nasce **desligado**. Ligar é opt-in explícito do dono (painel ou
  ``BUG_REPORT_ENABLED=true``); desligado, nem o relatório é montado.
- **Nada sai sem preview e aprovação.** ``prepare`` só monta o texto
  localmente; enviar (API) ou gerar o link pré-preenchido exige
  ``approved=True`` depois de a pessoa ver/editar/descartar o preview.
  Não existe caminho de envio silencioso, nem na autoevolução.
- O relatório é montado só com campos técnicos (erro resumido, versão,
  sistema, contexto técnico curto). Conversa, memória e dados pessoais
  não entram por construção — e tudo que entra passa por ``sanitize``,
  que remove chaves/tokens, e-mails, CPF, caminhos com nome de usuário
  e os valores secretos conhecidos das configurações.
- Sem conta obrigatória e sem servidor intermediário: com um token do
  GitHub do próprio usuário (se ele configurar um só para isso) a issue
  é criada direto na API do GitHub; sem token, sai um link de issue
  pré-preenchido e o texto copiável. Senha nunca é pedida nem guardada,
  e o token nunca vai no relatório nem no log.
- Anti-duplicata: cada erro tem uma assinatura estável; o que já foi
  reportado fica registrado localmente e o mesmo bug gera aviso em vez
  de uma segunda issue (forçar continua possível, com novo preview).

Por que Python: o recurso vive no núcleo/console/painel atuais, que são
Python; é a exceção declarada da regra "código novo em Rust" (módulo do
núcleo existente, migra junto quando o núcleo migrar).
"""

from __future__ import annotations

import hashlib
import json
import os
import platform
import re
import time
import traceback
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Iterable
from urllib.parse import quote

import httpx
import structlog

from akemi import __version__

logger = structlog.get_logger(__name__)

ORIGINAL_REPO = "Mateus0790/Akemi"
REGISTRY_FILE = "bug-reports.json"
MAX_BODY_CHARS = 6000
MAX_FIELD_CHARS = 1200
MAX_DIFF_CHARS = 2000

REDACTED = "[removido]"

# Padrões de segredo/dado pessoal que nunca podem ir numa issue pública.
_PATTERNS: tuple[tuple[re.Pattern[str], str], ...] = (
    # Authorization: Bearer/Basic xxx e "bearer xxx" solto
    (re.compile(r"(?i)\b(authorization\s*[:=]\s*)(?:bearer|basic|token)\s+\S+"), r"\1" + REDACTED),
    (re.compile(r"(?i)\bbearer\s+[A-Za-z0-9._\-+/=]{8,}"), "Bearer " + REDACTED),
    # Tokens conhecidos de provedores
    (re.compile(r"\bgh[pousr]_[A-Za-z0-9_]{20,}"), REDACTED),  # GitHub clássico
    (re.compile(r"\bgithub_pat_[A-Za-z0-9_]{20,}"), REDACTED),  # GitHub fine-grained
    (re.compile(r"\bsk-[A-Za-z0-9_\-]{16,}"), REDACTED),  # OpenAI e compatíveis
    (re.compile(r"\bnvapi-[A-Za-z0-9_\-]{10,}"), REDACTED),  # NVIDIA
    (re.compile(r"\bAKIA[0-9A-Z]{16}\b"), REDACTED),  # AWS access key
    (re.compile(r"\bxox[baprs]-[A-Za-z0-9\-]{10,}"), REDACTED),  # Slack
    (re.compile(r"\beyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{5,}"), REDACTED),  # JWT
    # nome=valor / nome: valor com nome de segredo
    (
        re.compile(
            r"(?i)\b([A-Za-z0-9_]*(?:api[_-]?key|token|secret|senha|password|passwd|credential|auth)[A-Za-z0-9_]*)"
            r"(\s*[:=]\s*)([\"']?)[^\s\"',;]{4,}\3"
        ),
        r"\1\2" + REDACTED,
    ),
    # URL com credencial ou parâmetro de segredo
    (re.compile(r"(://)[^/@\s:]+:[^/@\s]+@"), r"\1" + REDACTED + "@"),
    (re.compile(r"(?i)([?&](?:token|key|api_key|secret|password|auth)=)[^&\s]+"), r"\1" + REDACTED),
    # E-mail, CPF, cartão e telefone brasileiro com DDD
    (re.compile(r"\b[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}\b"), REDACTED),
    (re.compile(r"\b\d{3}\.\d{3}\.\d{3}-\d{2}\b"), REDACTED),
    # Cartão de 15 (Amex) ou 16 dígitos, com ou sem separadores.
    (re.compile(r"(?<!\d)(?:\d[ \-]?){14,15}\d(?!\d)"), REDACTED),
    # CPF compacto, sem pontuação: 11 dígitos seguidos.
    (re.compile(r"(?<!\d)\d{11}(?!\d)"), REDACTED),
    (re.compile(r"(?<!\d)(?:\+55[ \-]?)?\(?\d{2}\)?[ \-]?9\d{4}[ \-]?\d{4}(?!\d)"), REDACTED),
    # Caminhos com nome de usuário (Windows, Linux, macOS)
    (re.compile(r"(?i)([A-Z]:\\Users\\)[^\\/\s]+"), r"\1<usuário>"),
    (re.compile(r"(/(?:home|Users)/)[^/\s]+"), r"\1<usuário>"),
)


def sanitize(
    text: Any,
    *,
    secrets: Iterable[str] = (),
    username: str = "",
    home: str = "",
    max_chars: int = MAX_FIELD_CHARS,
) -> str:
    """Remove segredos e dados pessoais de um texto técnico.

    ``secrets`` são os valores reais conhecidos (chaves das configurações):
    eles são removidos literalmente, mesmo fora de qualquer padrão.
    """
    out = str(text or "")
    for secret in secrets:
        value = str(secret or "").strip()
        if len(value) >= 6:
            out = out.replace(value, REDACTED)
    if home:
        out = out.replace(home, "~").replace(home.replace("/", "\\"), "~")
    for pattern, repl in _PATTERNS:
        out = pattern.sub(repl, out)
    user = (username or "").strip()
    if len(user) >= 3:
        out = re.sub(rf"(?i)\b{re.escape(user)}\b", "<usuário>", out)
    out = out.strip()
    if len(out) > max_chars:
        out = out[:max_chars].rstrip() + "… [cortado]"
    return out


def _frame_label(filename: str) -> str:
    """Caminho do frame sem expor a máquina: só a parte do projeto."""
    path = filename.replace("\\", "/")
    for marker in ("/akemi/", "akemi/"):
        idx = path.rfind(marker)
        if idx >= 0:
            return "akemi/" + path[idx + len(marker) :]
    return Path(path).name or "?"


def summarize_exception(exc: BaseException) -> tuple[str, str, list[str]]:
    """(tipo, mensagem, frames resumidos) sem valores de variáveis locais."""
    frames = []
    for frame in traceback.extract_tb(exc.__traceback__)[-8:]:
        frames.append(f"{_frame_label(frame.filename)}:{frame.lineno} em {frame.name}")
    return type(exc).__name__, str(exc), frames


def error_signature(kind: str, message: str, frames: Iterable[str]) -> str:
    """Assinatura estável do erro: mesmo bug, mesma assinatura.

    Números, caminhos e segredos saem da conta para o mesmo erro em outra
    máquina (ou com outra porta/ID na mensagem) não virar issue nova.
    """
    normalized = sanitize(message, max_chars=400).lower()
    normalized = re.sub(r"\d+", "#", normalized)
    normalized = re.sub(r"\s+", " ", normalized).strip()
    frame_key = "|".join(re.sub(r":\d+ em ", " em ", frame) for frame in frames)
    raw = f"{kind}\n{normalized}\n{frame_key}"
    return hashlib.sha256(raw.encode("utf-8")).hexdigest()[:16]


@dataclass
class BugReport:
    """Um relatório pronto para preview. Ainda não saiu da máquina."""

    title: str
    body: str
    signature: str
    created_at: float = field(default_factory=time.time)
    self_change: bool = False

    def preview(self) -> str:
        return (
            "----- preview do reporte de bug (nada foi enviado) -----\n"
            f"Título: {self.title}\n\n{self.body}\n"
            "----- fim do preview -----\n"
            "Confira se não há nada pessoal. Para enviar: /bug_enviar · "
            "editar o contexto: /bug_editar <texto> · descartar: /bug_descartar"
        )

    def copyable_text(self) -> str:
        return f"{self.title}\n\n{self.body}"


@dataclass
class SendResult:
    status: str  # enviado | link | duplicado | descartado
    detail: str = ""
    url: str = ""
    copyable: str = ""

    def describe(self) -> str:
        if self.status == "enviado":
            return f"Bug reportado no repositório original: {self.url}"
        if self.status == "link":
            return (
                "Sem token do GitHub, nada foi enviado por mim. Abra o link, confira "
                f"e confirme no GitHub:\n{self.url}"
            )
        if self.status == "duplicado":
            return self.detail or "Esse bug já foi reportado; não vou enviar de novo."
        return self.detail or self.status


class BugReportError(RuntimeError):
    pass


class BugReporter:
    """Monta, mostra e (só com aprovação) envia reportes de bug."""

    def __init__(
        self,
        *,
        enabled: bool = False,
        data_dir: Path | None = None,
        repo: str = ORIGINAL_REPO,
        token: str = "",
        secrets: Iterable[str] = (),
        version: str = __version__,
        http: httpx.AsyncClient | None = None,
        api_url: str = "https://api.github.com",
    ) -> None:
        if not re.fullmatch(r"[\w.-]+/[\w.-]+", repo or ""):
            raise BugReportError("repositório do reporte precisa ser dono/repositorio")
        self.enabled = bool(enabled)
        self.data_dir = Path(data_dir) if data_dir is not None else None
        self.repo = repo
        self._token = (token or "").strip()
        # Os valores secretos conhecidos entram na limpeza, nunca no relatório.
        self._secrets = tuple(s for s in secrets if s) + ((self._token,) if self._token else ())
        self.version = version
        self._http = http
        self.api_url = api_url.rstrip("/")

    # ---------------------------------------------------------- registro
    @property
    def registry_path(self) -> Path | None:
        return self.data_dir / REGISTRY_FILE if self.data_dir is not None else None

    def registry(self) -> dict[str, dict[str, Any]]:
        path = self.registry_path
        if path is None:
            return {}
        try:
            raw = json.loads(path.read_text(encoding="utf-8"))
        except (FileNotFoundError, ValueError, OSError):
            return {}
        return raw if isinstance(raw, dict) else {}

    def _record(self, report: BugReport, status: str, url: str = "") -> None:
        path = self.registry_path
        if path is None:
            return
        items = self.registry()
        items[report.signature] = {
            "status": status,
            "url": url,
            "titulo": report.title,
            "em": time.time(),
        }
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_suffix(".tmp")
        tmp.write_text(json.dumps(items, ensure_ascii=False, indent=2), encoding="utf-8")
        tmp.replace(path)

    def _record_best_effort(self, report: BugReport, status: str, url: str = "") -> None:
        try:
            self._record(report, status, url)
        except OSError as exc:
            logger.warning("bug report registry write failed", error=str(exc))

    def already_reported(self, signature: str) -> dict[str, Any] | None:
        entry = self.registry().get(signature)
        # Só "enviado" conta: link pré-preenchido pode nunca ser aberto,
        # então ele continua repetível em vez de bloquear como duplicado.
        if isinstance(entry, dict) and entry.get("status") == "enviado":
            return entry
        return None

    # ---------------------------------------------------------- montar
    def _clean(self, text: Any, max_chars: int = MAX_FIELD_CHARS) -> str:
        return sanitize(
            text,
            secrets=self._secrets,
            username=_current_username(),
            home=str(Path.home()),
            max_chars=max_chars,
        )

    def prepare(
        self,
        *,
        error: BaseException | str,
        context: str = "",
        steps: str = "",
        self_change: bool = False,
        self_change_summary: str = "",
        self_change_diff: str = "",
    ) -> BugReport:
        """Monta o relatório localmente. Não envia nada, em nenhum caminho."""
        if not self.enabled:
            raise BugReportError(
                "reporte de bugs desligado (opt-in): ligue no painel ou com "
                "BUG_REPORT_ENABLED=true. Veja docs/REPORTE_BUGS.md"
            )
        if isinstance(error, BaseException):
            kind, message, frames = summarize_exception(error)
        else:
            kind, message, frames = "Erro relatado", str(error), []
        message = self._clean(message, 600) or "(sem mensagem)"
        frames = [self._clean(frame, 200) for frame in frames]
        signature = error_signature(kind, message, frames)

        title = self._clean(f"[bug] {kind}: {message}", 120)
        lines = [
            "Reporte opcional enviado por uma instalação da Akemi, com preview e "
            "aprovação da pessoa. Sem conversa, memória ou dados pessoais.",
            "",
            f"- Versão da Akemi: {self._clean(self.version, 40)}",
            f"- Sistema: {self._clean(_system_label(), 120)}",
            f"- Assinatura do erro: `{signature}`",
        ]
        if self_change:
            lines.append("- Origem: quebra após autoalteração de código/persona da Akemi")
        lines += ["", "## Erro", "", f"`{kind}: {message}`"]
        if frames:
            lines += ["", "Trecho resumido da pilha (sem valores locais):", "", "```text"]
            lines += frames
            lines.append("```")
        context = self._clean(context)
        if context:
            lines += ["", "## Contexto técnico", "", context]
        steps = self._clean(steps)
        if steps:
            lines += ["", "## Como reproduzir", "", steps]
        if self_change:
            summary = self._clean(self_change_summary)
            diff = self._clean(self_change_diff, MAX_DIFF_CHARS)
            if summary or diff:
                lines += ["", "## Autoalteração envolvida", ""]
                if summary:
                    lines.append(summary)
                if diff:
                    lines += ["", "```diff", diff, "```"]
        body = "\n".join(lines)
        if len(body) > MAX_BODY_CHARS:
            body = body[:MAX_BODY_CHARS].rstrip() + "\n\n… [cortado]"
        return BugReport(title=title, body=body, signature=signature, self_change=self_change)

    def duplicate_notice(self, report: BugReport) -> str:
        entry = self.already_reported(report.signature)
        if not entry:
            return ""
        when = time.strftime("%d/%m/%Y", time.localtime(float(entry.get("em") or 0)))
        url = str(entry.get("url") or "")
        extra = f" ({url})" if url else ""
        return (
            f"Esse mesmo bug já foi reportado em {when}{extra}. "
            "Não vou enviar de novo; se mudou algo, edite o contexto e force o envio."
        )

    # ---------------------------------------------------------- enviar
    def prefilled_url(self, report: BugReport) -> str:
        return f"https://github.com/{self.repo}/issues/new" f"?title={quote(report.title)}&body={quote(report.body)}"

    async def approve_and_send(
        self,
        report: BugReport,
        *,
        approved: bool,
        edited_title: str = "",
        edited_body: str = "",
        force: bool = False,
    ) -> SendResult:
        """Envia (ou gera o link) somente depois do preview aprovado.

        Texto editado passa pela limpeza de novo: editar não é caminho
        para vazar segredo. Sem ``approved=True``, nada sai.
        """
        if not self.enabled:
            raise BugReportError("reporte de bugs desligado (opt-in)")
        if not approved:
            raise BugReportError("nada foi enviado: o reporte precisa do preview aprovado pela pessoa")
        if edited_title.strip():
            report.title = self._clean(edited_title, 120)
        if edited_body.strip():
            report.body = self._clean(edited_body, MAX_BODY_CHARS)

        if not force and self.already_reported(report.signature):
            return SendResult("duplicado", detail=self.duplicate_notice(report))

        if not self._token:
            url = self.prefilled_url(report)
            self._record_best_effort(report, "link", url)
            return SendResult("link", url=url, copyable=report.copyable_text())

        url = await self._create_issue(report)
        # A issue já existe no GitHub: falhar ao gravar o registro local
        # (disco cheio, sem permissão) não pode virar erro que convida a
        # reenviar e duplicar a issue.
        self._record_best_effort(report, "enviado", url)
        logger.info("bug report sent", repo=self.repo, signature=report.signature)
        return SendResult("enviado", url=url, copyable=report.copyable_text())

    async def _create_issue(self, report: BugReport) -> str:
        client = self._http or httpx.AsyncClient(timeout=30.0)
        try:
            response = await client.post(
                f"{self.api_url}/repos/{self.repo}/issues",
                headers={
                    "Authorization": f"Bearer {self._token}",
                    "Accept": "application/vnd.github+json",
                    "X-GitHub-Api-Version": "2022-11-28",
                },
                json={"title": report.title, "body": report.body},
            )
        except httpx.HTTPError as exc:
            # A mensagem do erro de rede não leva o token nem o relatório.
            raise BugReportError(f"não consegui falar com o GitHub: {type(exc).__name__}") from exc
        finally:
            if self._http is None:
                await client.aclose()
        if response.status_code not in (200, 201):
            raise BugReportError(
                f"o GitHub recusou a issue (HTTP {response.status_code}); "
                "confira se o token tem permissão de Issues neste repositório"
            )
        try:
            url = str(response.json().get("html_url") or "")
        except ValueError:
            url = ""
        return url or f"https://github.com/{self.repo}/issues"

    def discard(self, report: BugReport) -> SendResult:
        """Descarta o preview. Nada é registrado como reportado."""
        logger.info("bug report discarded", signature=report.signature)
        return SendResult("descartado", detail="Reporte descartado. Nada saiu da máquina.")


def _current_username() -> str:
    for name in ("USERNAME", "USER", "LOGNAME"):
        value = os.environ.get(name, "").strip()
        if value:
            return value
    try:
        return Path.home().name
    except Exception:
        return ""


def _system_label() -> str:
    return f"{platform.system()} {platform.release()} ({platform.machine()}), Python {platform.python_version()}"
