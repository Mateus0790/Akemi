"""Provedor Anthropic (Messages API) via httpx."""

from __future__ import annotations

import httpx

from .base import LLMProvider, Message, ProviderError, TokenUsage

API_VERSION = "2023-06-01"


def _content(m: Message):
    if not m.images:
        return m.content
    return [
        {"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": img}}
        for img in m.images
    ] + [{"type": "text", "text": m.content}]


class AnthropicProvider(LLMProvider):
    name = "anthropic"

    def __init__(
        self,
        api_key: str,
        *,
        base_url: str = "https://api.anthropic.com/v1",
        timeout: float = 30.0,
        client: httpx.AsyncClient | None = None,
    ) -> None:
        self._client = client or httpx.AsyncClient(
            base_url=base_url,
            timeout=timeout,
            headers={
                "x-api-key": api_key,
                "anthropic-version": API_VERSION,
                "content-type": "application/json",
            },
        )

    async def complete(
        self,
        messages: list[Message],
        *,
        model: str,
        max_tokens: int = 300,
        temperature: float = 0.8,
        json_mode: bool = False,
    ) -> str:
        system = "\n\n".join(m.content for m in messages if m.role == "system")
        if json_mode:
            system += "\n\nResponda somente com um objeto JSON válido."
        convo = [
            {"role": m.role, "content": _content(m)}
            for m in messages
            if m.role != "system"
        ] or [{"role": "user", "content": "..."}]
        body = {
            "model": model,
            "max_tokens": max_tokens,
            "temperature": min(temperature, 1.0),
            "system": system,
            "messages": convo,
        }
        try:
            resp = await self._client.post("/messages", json=body)
            resp.raise_for_status()
            data = resp.json()
            usage = data.get("usage") or {}
            if usage:
                self.last_usage = TokenUsage(
                    input_tokens=int(usage.get("input_tokens") or 0),
                    output_tokens=int(usage.get("output_tokens") or 0),
                )
            parts = data.get("content", [])
            return "".join(p.get("text", "") for p in parts).strip()
        except (httpx.HTTPError, ValueError) as exc:
            raise ProviderError(f"anthropic: {exc}") from exc

    async def aclose(self) -> None:
        await self._client.aclose()
