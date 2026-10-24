from __future__ import annotations

import json
import logging
import os
import queue
import threading
import time
import urllib.request
from datetime import datetime, timezone
from typing import Any, Dict, List, Optional
from .context import current_context

logger = logging.getLogger("tokenledger")


class TokenLedgerClient:
    """
    High-throughput asynchronous client for recording and batching LLM usage events.
    Never raises exceptions into calling application code.
    """

    def __init__(
        self,
        api_url: Optional[str] = None,
        api_key: Optional[str] = None,
        batch_size: int = 50,
        flush_interval_seconds: float = 2.0,
        max_buffer_size: int = 10000,
    ):
        self.api_url = (api_url or os.getenv("TOKENLEDGER_API_URL") or "http://localhost:8000").rstrip("/")
        self.api_key = api_key or os.getenv("TOKENLEDGER_API_KEY") or ""
        self.batch_size = batch_size
        self.flush_interval_seconds = flush_interval_seconds
        self.max_buffer_size = max_buffer_size

        self._queue: queue.Queue = queue.Queue(maxsize=max_buffer_size)
        self._dropped_count = 0
        self._running = True
        self._lock = threading.Lock()

        # Start async worker daemon
        self._worker_thread = threading.Thread(target=self._worker_loop, daemon=True, name="TokenLedgerWorker")
        self._worker_thread.start()

    def record_usage(
        self,
        provider: str,
        model: str,
        input_tokens: int,
        output_tokens: int,
        cache_read_tokens: int = 0,
        cache_write_tokens: int = 0,
        latency_ms: int = 0,
        customer_id: Optional[str] = None,
        feature: Optional[str] = None,
        plan: Optional[str] = None,
        metadata: Optional[Dict[str, Any]] = None,
        ts: Optional[datetime] = None,
    ) -> None:
        """
        Record an LLM usage event non-blockingly. Overhead is strictly sub-millisecond.
        Inherits current context tags if not explicitly provided.
        """
        try:
            ctx = current_context()
            cid = customer_id or ctx.get("customer_id") or "untagged"
            feat = feature or ctx.get("feature") or "untagged"
            pln = plan or ctx.get("plan") or "untracked"

            event = {
                "ts": (ts or datetime.now(timezone.utc)).isoformat(),
                "provider": str(provider),
                "model": str(model),
                "customer_id": str(cid),
                "feature": str(feat),
                "plan": str(pln),
                "input_tokens": int(max(0, input_tokens)),
                "output_tokens": int(max(0, output_tokens)),
                "cache_read_tokens": int(max(0, cache_read_tokens)),
                "cache_write_tokens": int(max(0, cache_write_tokens)),
                "latency_ms": int(max(0, latency_ms)),
                "metadata": metadata,
            }

            try:
                self._queue.put_nowait(event)
            except queue.Full:
                with self._lock:
                    self._dropped_count += 1
                logger.warning(
                    "TokenLedger queue full (%d dropped). Increase max_buffer_size.",
                    self._dropped_count,
                )
        except Exception as e:
            # Code convention: SDK never raises into app code
            logger.debug("TokenLedger error recording usage: %s", e)

    def _worker_loop(self) -> None:
        last_flush = time.time()
        batch: List[Dict[str, Any]] = []

        while self._running:
            try:
                timeout = max(0.1, self.flush_interval_seconds - (time.time() - last_flush))
                try:
                    event = self._queue.get(timeout=timeout)
                    batch.append(event)
                    self._queue.task_done()
                except queue.Empty:
                    pass

                now = time.time()
                if len(batch) >= self.batch_size or (batch and (now - last_flush >= self.flush_interval_seconds)):
                    self._flush_batch(batch)
                    batch = []
                    last_flush = now
            except Exception as e:
                logger.debug("TokenLedger worker loop exception: %s", e)

        if batch:
            self._flush_batch(batch)

    def _flush_batch(self, batch: List[Dict[str, Any]]) -> None:
        if not batch:
            return
        endpoint = f"{self.api_url}/v1/events"
        payload = json.dumps({"events": batch}).encode("utf-8")
        headers = {
            "Content-Type": "application/json",
            "User-Agent": "TokenLedger-Python-SDK/0.1.0",
        }
        if self.api_key:
            headers["Authorization"] = f"Bearer {self.api_key}"

        try:
            req = urllib.request.Request(endpoint, data=payload, headers=headers, method="POST")
            with urllib.request.urlopen(req, timeout=5) as response:
                if response.status not in (200, 201, 202):
                    logger.warning("TokenLedger ingest responded with status: %d", response.status)
        except Exception as e:
            logger.debug("TokenLedger failed to flush batch: %s", e)

    def flush(self) -> None:
        """Flushes all queued events synchronously."""
        try:
            events = []
            while not self._queue.empty():
                try:
                    events.append(self._queue.get_nowait())
                    self._queue.task_done()
                except queue.Empty:
                    break
            if events:
                self._flush_batch(events)
        except Exception:
            pass

    def shutdown(self) -> None:
        """Gracefully flushes queue and stops background worker."""
        self._running = False
        self.flush()
        if self._worker_thread.is_alive():
            self._worker_thread.join(timeout=2.0)


_default_client: Optional[TokenLedgerClient] = None
_client_lock = threading.Lock()


def get_default_client() -> TokenLedgerClient:
    global _default_client
    if _default_client is None:
        with _client_lock:
            if _default_client is None:
                _default_client = TokenLedgerClient()
    return _default_client


def configure(api_url: Optional[str] = None, api_key: Optional[str] = None) -> TokenLedgerClient:
    global _default_client
    with _client_lock:
        if _default_client is not None:
            _default_client.shutdown()
        _default_client = TokenLedgerClient(api_url=api_url, api_key=api_key)
        return _default_client


def flush() -> None:
    get_default_client().flush()


def shutdown() -> None:
    get_default_client().shutdown()
