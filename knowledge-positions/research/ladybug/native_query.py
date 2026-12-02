"""Bounded, request-local native query interruption and aggregate profiling.

Ladybug 0.23.1 exposes Connection.interrupt and QueryResult timing APIs. Use
only the public native interrupt API. The alternate Python C API backend's
set_query_timeout wrapper schedules a timer at min(timeout/1000, .01), so
enabling it blindly could interrupt ordinary work after ten milliseconds.

A native interruption is cooperative, *not* a wall-clock request deadline.
Only the current query on its owned connection is interrupted, and the
watchdog is quiesced before a new query or permit release. No knowledge,
query text, parameters, result rows, credentials or traces are retained.
"""
from contextlib import contextmanager
from contextvars import ContextVar
from functools import wraps
from threading import Condition, Event, Thread
from time import monotonic
import os
import logging

DEFAULT_TIMEOUT_MS = 60_000
MAX_TIMEOUT_MS = 300_000
_ACTIVE = ContextVar("ladybug_native_query_session", default=None)
# Finalizing/rolling back a transaction and explicit checkpoint recovery must
# run to their real outcome. Never interrupt these control statements.
_CONTROL = frozenset(("BEGIN", "COMMIT", "ROLLBACK", "CHECKPOINT"))


class NativeQueryTimeout(RuntimeError):
    """A native query actually interrupted after the configured budget."""


class NativeQueryCancelled(RuntimeError):
    """An interrupted or not-started read after caller cancellation."""


def configured_timeout_ms():
    value = int(os.environ.get("JITK_LADYBUG_QUERY_TIMEOUT_MS", DEFAULT_TIMEOUT_MS))
    if not 1 <= value <= MAX_TIMEOUT_MS:
        raise ValueError("JITK_LADYBUG_QUERY_TIMEOUT_MS must be 1..300000")
    return value


def profile_enabled():
    return os.environ.get("JITK_LADYBUG_QUERY_PROFILE", "0") == "1"


def policy():
    return {"timeout_ms_per_query": configured_timeout_ms(),
            "interruption": "cooperative native connection interrupt; includes compilation/execution, not a hard elapsed-time SLA",
            "transaction_control": "never interrupted; await commit/rollback/checkpoint result",
            "caller_cancellation": "read-only snapshot operations interrupt current native query; other operations reconcile or finish",
            "profile": "bounded aggregate native compile/execution and Python materialization/elapsed timings",
            "enabled": profile_enabled(),
            "enable_profile": "JITK_LADYBUG_QUERY_PROFILE=1",
            "profile_output": "read envelope data.native_query_profile; mutation profile logged, receipt unchanged"}


class QueryCancellation:
    """A cancellation for one read request; not shared between connections."""
    def __init__(self):
        self.event = Event()

    def cancel(self):
        self.event.set()


class QuerySession:
    def __init__(self, cancellation=None):
        self.timeout_ms = configured_timeout_ms()
        self.profiling = profile_enabled()
        self.cancellation = cancellation
        self.cv = Condition()
        self.active = None
        self.closed = False
        self.watchdog = None
        self.stats = {}

    def _watch(self):
        with self.cv:
            while not self.closed:
                active = self.active
                if active is None:
                    self.cv.wait()
                    continue
                now = monotonic()
                cancelled = self.cancellation is not None and self.cancellation.event.is_set()
                if not cancelled and now < active["deadline"]:
                    self.cv.wait(min(active["deadline"] - now, .05) if self.cancellation else active["deadline"] - now)
                    continue
                if not active["reason"]:
                    active["reason"] = "cancelled" if cancelled else "timeout"
                # Hold the same lock as finish(): no delayed interrupt may hit
                # the next query or a connection already closed/released.
                try:
                    active["connection"].interrupt()
                except RuntimeError:
                    pass
                active["interrupts"] += 1
                # An interrupt delivered during compilation can be cleared at
                # execution start. Repeat only while this same query is active.
                self.cv.wait(.05)

    def begin(self, connection, query):
        word = (query.lstrip().split(None, 1) or [""])[0].rstrip(";").upper()
        control = word in _CONTROL
        if not control and self.cancellation and self.cancellation.event.is_set():
            raise NativeQueryCancelled("Read cancelled before next native query")
        ticket = {"connection": connection, "deadline": monotonic() + self.timeout_ms / 1000,
                  "reason": None, "interrupts": 0,
                  "group": "transaction_control" if control else "bulk_copy" if word == "COPY" else "query"}
        if not control:
            with self.cv:
                if self.active is not None:
                    raise RuntimeError("Native query session cannot share active connections")
                self.active = ticket
                if self.watchdog is None:
                    self.watchdog = Thread(target=self._watch, name="jitk-native-query-deadline", daemon=True)
                    self.watchdog.start()
                self.cv.notify_all()
        return ticket

    def finish(self, ticket, error, elapsed, compile_ms, execute_ms, materialize_ms):
        with self.cv:
            if self.active is ticket:
                self.active = None
                self.cv.notify_all()
            reason = ticket["reason"]
        interrupted = reason and isinstance(error, RuntimeError) and str(error).rstrip(".") == "Interrupted"
        if self.profiling:
            group = self.stats.setdefault(ticket["group"], {
                "queries": 0, "failed": 0, "timeouts": 0, "cancelled": 0, "interrupt_requests": 0,
                "native_summary_queries": 0, "native_compile_ms": 0., "native_execute_ms": 0., 
                "materialize_ms": 0., "elapsed_ms": 0., "max_elapsed_ms": 0.})
            group["queries"] += 1
            group["failed"] += error is not None
            group["timeouts"] += bool(interrupted and reason == "timeout")
            group["cancelled"] += bool(interrupted and reason == "cancelled")
            group["interrupt_requests"] += ticket["interrupts"]
            if compile_ms is not None and execute_ms is not None:
                group["native_summary_queries"] += 1
                group["native_compile_ms"] += compile_ms
                group["native_execute_ms"] += execute_ms
            group["materialize_ms"] += materialize_ms
            group["elapsed_ms"] += elapsed
            group["max_elapsed_ms"] = max(group["max_elapsed_ms"], elapsed)
        if interrupted:
            if reason == "timeout":
                raise NativeQueryTimeout("Native query interrupted after configured budget") from error
            raise NativeQueryCancelled("Read cancelled during native query") from error

    def snapshot(self):
        return {"timeout_ms_per_query": self.timeout_ms,
                "scope": "current native operation; excludes request queue, provider reads, transport and other application phases",
                "groups": {group: {name: round(value, 3) if isinstance(value, float) else value
                                   for name, value in stats.items()} for group, stats in self.stats.items()}}

    def close(self):
        with self.cv:
            self.closed = True
            self.cv.notify_all()
        if self.watchdog is not None:
            self.watchdog.join()


def active_session():
    return _ACTIVE.get()


@contextmanager
def query_session(cancellation=None):
    existing = active_session()
    if existing is not None:
        yield existing
        return
    session = QuerySession(cancellation)
    token = _ACTIVE.set(session)
    try:
        yield session
    finally:
        session.close()
        _ACTIVE.reset(token)


def native_call(fn, args, cancellation=None):
    """Keep one scoped watchdog alive until this worker really finishes."""
    with query_session(cancellation):
        return fn(*args)


def profile_operation(fn):
    """Decorate a local native invocation; attach transient data after receipt storage."""
    @wraps(fn)
    def wrapped(self, op, args):
        with query_session() as session:
            result = fn(self, op, args)
            if session.profiling and session.stats and isinstance(result, dict) and isinstance(result.get("data"), dict):
                profile = session.snapshot()
                # Mutation acknowledgements and historical replays retain their
                # existing byte/field identity. Opt-in mutation metrics go to
                # the existing owner diagnostic log, not into the knowledge
                # store/receipt and not to a second metrics stream.
                if result.get("operation_id") is not None and op != "status":
                    logging.getLogger(__name__).warning("JITK native profile: %s", profile)
                else:
                    result["data"]["native_query_profile"] = profile
            return result
    return wrapped
