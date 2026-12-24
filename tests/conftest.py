"""Isolamento de ambiente da suíte.

Os testes rodam sem rede (LLM falso, servidores locais). Variáveis de proxy
do ambiente (http_proxy, ALL_PROXY etc.) vazam para os clientes httpx criados
pelo código e quebram até URLs locais/falsas — ex.: httpx.InvalidURL ao
interpretar o proxy da máquina. Limpar aqui deixa a suíte hermética em
qualquer máquina, com ou sem proxy configurado.
"""

import os

import pytest

_PROXY_VARS = (
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
)


@pytest.fixture(autouse=True)
def _sem_proxy_do_ambiente(monkeypatch):
    for nome in _PROXY_VARS:
        monkeypatch.delenv(nome, raising=False)
    monkeypatch.setenv("NO_PROXY", "*")
    monkeypatch.setenv("no_proxy", "*")
    yield


# Alguns módulos leem o ambiente na importação/coleta, antes das fixtures.
for _nome in _PROXY_VARS:
    os.environ.pop(_nome, None)
os.environ.setdefault("NO_PROXY", "*")
os.environ.setdefault("no_proxy", "*")
