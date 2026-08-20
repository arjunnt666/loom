"""Loom Python helpers for job JSON."""
from __future__ import annotations
from typing import Any, Dict

def is_retryable(job: Dict[str, Any]) -> bool:
    attempts = int(job.get("attempts", 0))
    max_attempts = int(job.get("max_attempts", 1))
    status = job.get("status")
    return status in ("pending", "failed") and attempts < max_attempts

def version() -> str:
    return "0.1.0"

__all__ = ["is_retryable", "version"]
