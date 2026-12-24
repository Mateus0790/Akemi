"""Provedor para qualquer API compatível com OpenAI Chat Completions.

Cobre NVIDIA NIM, OpenAI, Ollama (``/v1``), servidor do llama.cpp, LM Studio,
Groq, OpenRouter etc. Usa só ``httpx`` para não depender de SDKs pesados.
"""

from __future__ import annotations

import json
from typing import AsyncIterator

import httpx
import structlog

from .base import LLMProvider, Message, ProviderError, TokenUsage

logger = structlog.get_logger()


def _raise_for_status(resp: httpx.Response, name: str) -> None:
    """Como ``raise_for_status``, mas com o motivo que a API mandou no corpo."""
    if resp.status_code >= 400:
        raise ProviderError(f"{name}: HTTP {resp.status_code}: {resp.text[:300]}")


class OpenAICompatibleProvider(LLMProvider):
    def __init__(
        self,
        base_url: str,
        api_key: str = "",
        *,
        name: str = "openai-compatible",
        timeout: float = 30.0,
        client: httpx.AsyncClient | None = None,
    ) -> None:
        self.name = name
        headers = {"Content-Type": "application/json"}
        if api_key:
            headers["Authorization"] = f"Bearer {api_key}"
        self._client = client or httpx.AsyncClient(
            base_url=base_url.rstrip("/"), headers=headers, timeout=timeout
        )

    @staticmethod
    def _content(m: Message):
        if not m.images:
            return m.content
        return [{"type": "text", "text": m.content}] + [
            {"type": "image_url", "image_url": {"url": f"data:image/jpeg;base64,{img}"}}
            for img in m.images
        ]

    @classmethod
    def _body(cls, messages, model, max_tokens, temperature, json_mode=False, stream=False):
        body = {
            "model": model,
            # Mensagem de assistente vazia derruba o pedido inteiro (400) em vários
            # provedores; não acrescenta nada à conversa, então sai.
            "messages": [
                {"role": m.role, "content": cls._content(m)}
                for m in messages
                if m.role != "assistant" or m.content.strip() or m.images
            ],
            "max_tokens": max_tokens,
            "temperature": temperature,
            "stream": stream,
        }
        if json_mode:
            body["response_format"] = {"type": "json_object"}
        return body

    async def complete(
        self,
        messages: list[Message],
        *,
        model: str,
        max_tokens: int = 300,
        temperature: float = 0.8,
        json_mode: bool = False,
    ) -> str:
        body = self._body(messages, model, max_tokens, temperature, json_mode)
        try:
            resp = await self._client.post("/chat/completions", json=body)
            if resp.status_code == 400 and json_mode:
                # Nem todo modelo aceita response_format; tenta de novo sem ele.
                body.pop("response_format", None)
                resp = await self._client.post("/chat/completions", json=body)
            _raise_for_status(resp, self.name)
            data = resp.json()
            self._record_usage(data.get("usage"))
            return (data["choices"][0]["message"].get("content") or "").strip()
        except (httpx.HTTPError, KeyError, IndexError, ValueError) as exc:
            raise ProviderError(f"{self.name}: {type(exc).__name__}: {exc}") from exc

    def _record_usage(self, usage) -> None:
        if isinstance(usage, dict) and usage:
            self.last_usage = TokenUsage(
                input_tokens=int(usage.get("prompt_tokens") or usage.get("input_tokens") or 0),
                output_tokens=int(usage.get("completion_tokens") or usage.get("output_tokens") or 0),
            )

    async def stream(
        self,
        messages: list[Message],
        *,
        model: str,
        max_tokens: int = 300,
        temperature: float = 0.8,
    ) -> AsyncIterator[str]:
        body = self._body(messages, model, max_tokens, temperature, stream=True)
        # Pede o usage no fim do stream (para o teto de custo); provedor que
        # não aceita responde 400 e a gente tenta de novo sem pedir.
        body["stream_options"] = {"include_usage": True}
        for attempt in range(2):
            try:
                async with self._client.stream("POST", "/chat/completions", json=body) as resp:
                    if resp.status_code == 400 and attempt == 0 and "stream_options" in body:
                        await resp.aread()
                        body.pop("stream_options", None)
                        continue
                    if resp.status_code >= 400:
                        await resp.aread()
                    _raise_for_status(resp, self.name)
                    done = False
                    # Consome o stream até o fim (sem ``break``) para o httpx
                    # fechar os geradores internos corretamente.
                    async for line in resp.aiter_lines():
                        if done or not line.startswith("data:"):
                            continue
                        chunk = line[5:].strip()
                        if chunk == "[DONE]":
                            done = True
                            continue
                        try:
                            data = json.loads(chunk)
                        except ValueError:
                            continue
                        if isinstance(data, dict) and data.get("usage"):
                            self._record_usage(data["usage"])
                        try:
                            delta = data["choices"][0]["delta"].get("content")
                        except (KeyError, IndexError, TypeError):
                            continue
                        if delta:
                            yield delta
                return
            except httpx.HTTPError as exc:
                raise ProviderError(f"{self.name}: {type(exc).__name__}: {exc}") from exc

    async def aclose(self) -> None:
        await self._client.aclose()
