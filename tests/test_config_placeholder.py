"""Placeholder do .env.example conta como não configurado (Settings).

O wizard de primeira vez vive em Rust (rust-core/akemi-setup); aqui só a
regra que impede o lado Python de aceitar o exemplo como chave válida.
"""

from __future__ import annotations

from akemi.core.config import Settings, is_placeholder


def test_placeholder_conta_como_vazio() -> None:
    assert is_placeholder("")
    assert is_placeholder(None)
    assert is_placeholder("nvapi-TROQUE-PELA-SUA-CHAVE")
    assert not is_placeholder("nvapi-abc123def456")


def test_settings_zera_placeholder() -> None:
    settings = Settings(nvidia_api_key="nvapi-TROQUE-PELA-SUA-CHAVE", _env_file=None)
    assert settings.nvidia_api_key == ""
