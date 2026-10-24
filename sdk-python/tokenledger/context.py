from __future__ import annotations

import contextvars
from contextlib import contextmanager
from typing import Any, Dict, Generator, Optional

_current_tags: contextvars.ContextVar[Dict[str, Any]] = contextvars.ContextVar(
    "tokenledger_tags", default={}
)


@contextmanager
def tag(
    customer_id: Optional[str] = None,
    feature: Optional[str] = None,
    plan: Optional[str] = None,
    **kwargs: Any,
) -> Generator[Dict[str, Any], None, None]:
    """
    Context manager to tag LLM calls with FinOps attribution metadata.

    Example:
        with tokenledger.tag(customer_id="cust_123", feature="chat", plan="enterprise"):
            response = openai.chat.completions.create(...)
    """
    prev = _current_tags.get().copy()
    new_tags = prev.copy()

    if customer_id is not None:
        new_tags["customer_id"] = str(customer_id)
    if feature is not None:
        new_tags["feature"] = str(feature)
    if plan is not None:
        new_tags["plan"] = str(plan)

    for k, v in kwargs.items():
        if v is not None:
            new_tags[k] = v

    token = _current_tags.set(new_tags)
    try:
        yield new_tags
    finally:
        _current_tags.reset(token)


def current_context() -> Dict[str, Any]:
    """Returns a copy of active FinOps tags in current context."""
    return _current_tags.get().copy()


def get_tag(key: str, default: Any = None) -> Any:
    """Retrieve single tag value from current context."""
    return _current_tags.get().get(key, default)
