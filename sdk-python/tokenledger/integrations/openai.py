from __future__ import annotations

import time
from typing import Any, Callable
from ..client import get_default_client
from ..context import current_context


def instrument_openai_client(client: Any) -> Any:
    """
    Instruments an OpenAI client instance to automatically record token usage to TokenLedger.
    Hooks into `client.chat.completions.create`.
    """
    if not hasattr(client, "chat") or not hasattr(client.chat, "completions"):
        return client

    original_create = client.chat.completions.create

    def wrapped_create(*args: Any, **kwargs: Any) -> Any:
        start_time = time.perf_counter()
        response = original_create(*args, **kwargs)
        duration_ms = int((time.perf_counter() - start_time) * 1000)

        try:
            model = kwargs.get("model", getattr(response, "model", "unknown-openai"))
            usage = getattr(response, "usage", None)

            if usage:
                in_tokens = getattr(usage, "prompt_tokens", 0)
                out_tokens = getattr(usage, "completion_tokens", 0)
                prompt_details = getattr(usage, "prompt_tokens_details", None)
                cache_read = getattr(prompt_details, "cached_tokens", 0) if prompt_details else 0

                get_default_client().record_usage(
                    provider="openai",
                    model=model,
                    input_tokens=in_tokens,
                    output_tokens=out_tokens,
                    cache_read_tokens=cache_read,
                    cache_write_tokens=0,
                    latency_ms=duration_ms,
                )
        except Exception:
            pass  # Never bubble instrumentation exceptions

        return response

    client.chat.completions.create = wrapped_create
    return client
