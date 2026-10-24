from __future__ import annotations

import time
from typing import Any
from ..client import get_default_client


def instrument_anthropic_client(client: Any) -> Any:
    """
    Instruments an Anthropic client instance to automatically record token usage to TokenLedger.
    Hooks into `client.messages.create`.
    """
    if not hasattr(client, "messages") or not hasattr(client.messages, "create"):
        return client

    original_create = client.messages.create

    def wrapped_create(*args: Any, **kwargs: Any) -> Any:
        start_time = time.perf_counter()
        response = original_create(*args, **kwargs)
        duration_ms = int((time.perf_counter() - start_time) * 1000)

        try:
            model = kwargs.get("model", getattr(response, "model", "unknown-anthropic"))
            usage = getattr(response, "usage", None)

            if usage:
                in_tokens = getattr(usage, "input_tokens", 0)
                out_tokens = getattr(usage, "output_tokens", 0)
                cache_read = getattr(usage, "cache_read_input_tokens", 0)
                cache_write = getattr(usage, "cache_creation_input_tokens", 0)

                get_default_client().record_usage(
                    provider="anthropic",
                    model=model,
                    input_tokens=in_tokens,
                    output_tokens=out_tokens,
                    cache_read_tokens=cache_read,
                    cache_write_tokens=cache_write,
                    latency_ms=duration_ms,
                )
        except Exception:
            pass

        return response

    client.messages.create = wrapped_create
    return client
