"""Sobe o llama-server local (OpenAI-compatible) sem o usuário abrir o Ollama.

O painel Rust baixa o binário e o ``.gguf`` para ``data/llm``. Aqui o núcleo
só localiza o que já está no disco, monta o comando e liga/desliga o processo
escondido (``CREATE_NO_WINDOW`` no Windows). Quem já aponta
``LLAMACPP_BASE_URL`` para um servidor próprio continua igual: isto só entra
quando ``LOCAL_LLM_MANAGED=true``.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING
from urllib.error import URLError
from urllib.request import urlopen

import structlog

if TYPE_CHECKING:
    from akemi.core.config import Settings

logger = structlog.get_logger()

CREATE_NO_WINDOW = 0x08000000
LOCAL_ALIAS = "akemi-local"
DEFAULT_HOST = "127.0.0.1"


@dataclass(frozen=True)
class LaunchPlan:
    program: Path
    args: tuple[str, ...]
    host: str
    port: int

    @property
    def base_url(self) -> str:
        return f"http://{self.host}:{self.port}/v1"

    def argv(self) -> list[str]:
        return [str(self.program), *self.args]


def llm_dir(data_dir: Path) -> Path:
    return Path(data_dir) / "llm"


def server_name() -> str:
    return "llama-server.exe" if sys.platform == "win32" else "llama-server"


def find_server(data_dir: Path) -> Path | None:
    """Procura o binário em data/llm/bin (e um nível abaixo, como vem no zip)."""
    root = llm_dir(data_dir) / "bin"
    names = {server_name(), "llama-server.exe", "llama-server"}
    if root.is_dir():
        for dirpath, _dirs, files in os.walk(root):
            for name in files:
                if name in names:
                    return Path(dirpath) / name
    found = shutil.which(server_name()) or shutil.which("llama-server")
    return Path(found) if found else None


def find_model(data_dir: Path, configured: str = "") -> Path | None:
    if configured:
        path = Path(configured)
        if not path.is_absolute():
            path = Path(data_dir).parent / path if not path.exists() else path
        if path.is_file():
            return path
        alt = Path(configured)
        if alt.is_file():
            return alt
    models = llm_dir(data_dir) / "models"
    if models.is_dir():
        ggufs = sorted(models.glob("*.gguf"))
        if ggufs:
            return ggufs[0]
    return None


def gpu_layers_for_env() -> int | None:
    """Override de ambiente, se alguém definiu AKEMI_LLM_GPU_LAYERS."""
    flag = os.environ.get("AKEMI_LLM_GPU_LAYERS", "").strip()
    if not flag:
        return None
    try:
        return max(0, int(flag))
    except ValueError:
        return None


def detect_gpu_layers() -> int:
    """99 se houver placa NVIDIA visível; senão 0. Sem nvidia-smi, fica na CPU."""
    try:
        out = subprocess.run(  # noqa: S603
            ["nvidia-smi", "--query-gpu=memory.total", "--format=csv,noheader,nounits"],
            capture_output=True,
            timeout=3,
            check=False,
        )
        if out.returncode == 0 and out.stdout.strip():
            first = out.stdout.decode("utf-8", "replace").splitlines()[0].strip()
            if float(first) >= 2048:
                return 99
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return 0
    return 0


def resolve_gpu_layers(settings: "Settings | None" = None) -> int:
    """Camadas: variável de ambiente, depois o que o painel gravou, depois a placa."""
    env = gpu_layers_for_env()
    if env is not None:
        return env
    if settings is not None and int(getattr(settings, "local_llm_gpu_layers", -1)) >= 0:
        return int(settings.local_llm_gpu_layers)
    return detect_gpu_layers()


def build_command(
    server: Path,
    model: Path,
    *,
    port: int = 8080,
    host: str = DEFAULT_HOST,
    gpu_layers: int | None = None,
    threads: int | None = None,
    ctx_size: int = 4096,
) -> LaunchPlan:
    layers = resolve_gpu_layers() if gpu_layers is None else gpu_layers
    n_threads = threads or max(1, min(8, os.cpu_count() or 1))
    args = (
        "--model",
        str(model),
        "--host",
        host,
        "--port",
        str(port),
        "--alias",
        LOCAL_ALIAS,
        "--ctx-size",
        str(ctx_size),
        "--threads",
        str(n_threads),
        "--n-gpu-layers",
        str(layers),
    )
    return LaunchPlan(server, args, host, port)


def health_ok(port: int, host: str = DEFAULT_HOST, timeout_s: float = 0.4) -> bool:
    try:
        with urlopen(f"http://{host}:{port}/health", timeout=timeout_s) as resp:  # noqa: S310
            return 200 <= getattr(resp, "status", 200) < 500
    except (URLError, OSError, TimeoutError, ValueError):
        return False


def _popen_kwargs() -> dict:
    kw: dict = {"stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
    if sys.platform == "win32":
        kw["creationflags"] = CREATE_NO_WINDOW
    return kw


class LocalLlamaServer:
    """Processo do llama-server gerenciado pelo núcleo."""

    def __init__(self) -> None:
        self.proc: subprocess.Popen | None = None
        self.plan: LaunchPlan | None = None

    @property
    def running(self) -> bool:
        if self.proc is not None and self.proc.poll() is None:
            return True
        if self.plan is not None:
            return health_ok(self.plan.port, self.plan.host)
        return False

    def start(self, settings: "Settings", *, wait_s: float = 20.0) -> str | None:
        """Liga o servidor se ``local_llm_managed``. Devolve a base_url ou None."""
        if not settings.local_llm_managed:
            return None
        data = Path(settings.data_dir)
        port = int(settings.local_llm_port or 8080)
        if health_ok(port):
            url = f"http://{DEFAULT_HOST}:{port}/v1"
            logger.info("local llama-server already up", url=url)
            return url
        server = find_server(data)
        model = find_model(data, settings.local_llm_model)
        if server is None or model is None:
            logger.warning(
                "local llm managed but files missing",
                server=str(server) if server else "",
                model=str(model) if model else settings.local_llm_model,
            )
            return None
        plan = build_command(server, model, port=port, gpu_layers=resolve_gpu_layers(settings))
        self.plan = plan
        logger.info("starting local llama-server", argv=plan.argv())
        self.proc = subprocess.Popen(plan.argv(), **_popen_kwargs())  # noqa: S603
        deadline = time.time() + wait_s
        while time.time() < deadline:
            if health_ok(port):
                return plan.base_url
            if self.proc.poll() is not None:
                logger.error("local llama-server exited", code=self.proc.returncode)
                return None
            time.sleep(0.25)
        logger.warning("local llama-server still starting", url=plan.base_url)
        return plan.base_url

    def stop(self) -> None:
        proc, self.proc = self.proc, None
        if proc is None:
            return
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)
        logger.info("local llama-server stopped")


def uses_managed_llamacpp(settings: "Settings") -> bool:
    if not settings.local_llm_managed:
        return False
    names = {settings.brain_provider, settings.effective_deep_provider, *settings.brain_fallback}
    return "llamacpp" in names
