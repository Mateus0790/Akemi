"""Cérebro local gerenciado: comando, arquivos e provedor llamacpp."""

from pathlib import Path

from akemi.brain.local_llm import (
    LOCAL_ALIAS,
    LocalLlamaServer,
    build_command,
    find_model,
    find_server,
    resolve_gpu_layers,
    uses_managed_llamacpp,
)
from akemi.brain.providers import OpenAICompatibleProvider, build_provider
from akemi.core.config import Settings


def test_build_command_is_openai_localhost():
    plan = build_command(Path("llama-server"), Path("modelo.gguf"), port=8080, gpu_layers=0, threads=4)
    argv = plan.argv()
    assert plan.base_url == "http://127.0.0.1:8080/v1"
    assert "--host" in argv and "127.0.0.1" in argv
    assert "--port" in argv and "8080" in argv
    assert "--alias" in argv and LOCAL_ALIAS in argv
    assert "--n-gpu-layers" in argv and "0" in argv
    assert str(Path("modelo.gguf")) in argv


def test_find_server_and_model(tmp_path):
    bindir = tmp_path / "llm" / "bin" / "nested"
    bindir.mkdir(parents=True)
    exe = bindir / "llama-server.exe"
    exe.write_bytes(b"x")
    models = tmp_path / "llm" / "models"
    models.mkdir(parents=True)
    gguf = models / "qwen.gguf"
    gguf.write_bytes(b"g")
    assert find_server(tmp_path) == exe
    assert find_model(tmp_path) == gguf
    assert find_model(tmp_path, str(gguf)) == gguf


def test_managed_llamacpp_points_to_local_port():
    s = Settings(_env_file=None, local_llm_managed=True, local_llm_port=8099, brain_provider="llamacpp")
    p = build_provider("llamacpp", s)
    inner = getattr(p, "inner", p)
    assert isinstance(inner, OpenAICompatibleProvider)
    assert str(inner._client.base_url).rstrip("/") == "http://127.0.0.1:8099/v1"


def test_unmanaged_keeps_configured_llamacpp_url():
    s = Settings(_env_file=None, local_llm_managed=False, llamacpp_base_url="http://localhost:8080/v1")
    p = build_provider("llamacpp", s)
    inner = getattr(p, "inner", p)
    assert "8080" in str(inner._client.base_url)


def test_uses_managed_only_when_llamacpp_is_in_the_chain():
    off = Settings(_env_file=None, local_llm_managed=False, brain_provider="llamacpp")
    nim = Settings(_env_file=None, local_llm_managed=True, brain_provider="nim", nvidia_api_key="k")
    local = Settings(_env_file=None, local_llm_managed=True, brain_provider="llamacpp")
    fallback = Settings(
        _env_file=None, local_llm_managed=True, brain_provider="nim", nvidia_api_key="k", brain_fallback=["llamacpp"]
    )
    assert uses_managed_llamacpp(off) is False
    assert uses_managed_llamacpp(nim) is False
    assert uses_managed_llamacpp(local) is True
    assert uses_managed_llamacpp(fallback) is True


def test_start_without_files_returns_none(tmp_path):
    s = Settings(_env_file=None, data_dir=tmp_path, local_llm_managed=True, brain_provider="llamacpp")
    server = LocalLlamaServer()
    assert server.start(s, wait_s=0.1) is None
    server.stop()


def test_resolve_gpu_layers_uses_panel_setting(monkeypatch):
    monkeypatch.delenv("AKEMI_LLM_GPU_LAYERS", raising=False)
    s = Settings(_env_file=None, local_llm_gpu_layers=32)
    assert resolve_gpu_layers(s) == 32
    cpu = Settings(_env_file=None, local_llm_gpu_layers=0)
    assert resolve_gpu_layers(cpu) == 0
    plan = build_command(Path("llama-server"), Path("m.gguf"), gpu_layers=resolve_gpu_layers(s))
    assert plan.argv()[plan.argv().index("--n-gpu-layers") + 1] == "32"


def test_resolve_gpu_layers_env_wins(monkeypatch):
    monkeypatch.setenv("AKEMI_LLM_GPU_LAYERS", "99")
    s = Settings(_env_file=None, local_llm_gpu_layers=0)
    assert resolve_gpu_layers(s) == 99


def test_ollama_and_nim_still_build():
    ollama = build_provider("ollama", Settings(_env_file=None, brain_provider="ollama"))
    assert ollama.name == "ollama"
    nim = build_provider("nim", Settings(_env_file=None, nvidia_api_key="nvapi-x"))
    assert nim.name == "nim"
