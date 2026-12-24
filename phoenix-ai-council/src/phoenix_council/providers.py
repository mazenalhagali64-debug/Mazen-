"""Provider adapters. SDK imports are lazy so either provider can be used alone."""

from __future__ import annotations

import os
from typing import Protocol


class Provider(Protocol):
    name: str

    def complete(self, *, system: str, prompt: str) -> str:
        """Return one text response."""


class ProviderConfigurationError(RuntimeError):
    """Raised when a provider is requested without its SDK or API key."""


class OpenAIProvider:
    name = "OpenAI"

    def __init__(self, api_key: str | None = None, model: str | None = None) -> None:
        key = api_key or os.getenv("OPENAI_API_KEY")
        if not key:
            raise ProviderConfigurationError("OPENAI_API_KEY is not set")
        try:
            from openai import OpenAI
        except ImportError as exc:
            raise ProviderConfigurationError(
                'Install the OpenAI extra with: pip install -e ".[openai]"'
            ) from exc
        self._client = OpenAI(api_key=key)
        self._model = model or os.getenv("OPENAI_MODEL", "gpt-4.1-mini")

    def complete(self, *, system: str, prompt: str) -> str:
        response = self._client.chat.completions.create(
            model=self._model,
            messages=[
                {"role": "system", "content": system},
                {"role": "user", "content": prompt},
            ],
        )
        content = response.choices[0].message.content
        return content or ""


class AnthropicProvider:
    name = "Anthropic"

    def __init__(self, api_key: str | None = None, model: str | None = None) -> None:
        key = api_key or os.getenv("ANTHROPIC_API_KEY")
        if not key:
            raise ProviderConfigurationError("ANTHROPIC_API_KEY is not set")
        try:
            from anthropic import Anthropic
        except ImportError as exc:
            raise ProviderConfigurationError(
                'Install the Anthropic extra with: pip install -e ".[anthropic]"'
            ) from exc
        self._client = Anthropic(api_key=key)
        self._model = model or os.getenv(
            "ANTHROPIC_MODEL", "claude-3-5-haiku-latest"
        )

    def complete(self, *, system: str, prompt: str) -> str:
        response = self._client.messages.create(
            model=self._model,
            max_tokens=2048,
            system=system,
            messages=[{"role": "user", "content": prompt}],
        )
        return "\n".join(
            block.text for block in response.content if getattr(block, "type", None) == "text"
        )


def configured_providers() -> list[Provider]:
    """Build adapters for configured keys; never prints or returns credentials."""
    providers: list[Provider] = []
    if os.getenv("OPENAI_API_KEY"):
        providers.append(OpenAIProvider())
    if os.getenv("ANTHROPIC_API_KEY"):
        providers.append(AnthropicProvider())
    return providers
