"""Real pinned engine cooperative timeout, cancellation, profile and receipt boundaries.

The expensive workload is injected at the seam execute boundary; there is no
mocked DB, result, transaction manager or native interrupt. All sources and
metadata are fixture-only and removed with a temporary directory.
"""
from pathlib import Path
import asyncio
import json
import os
import sys
import tempfile
import threading
from time import monotonic
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam
from native_query import NativeQueryTimeout, query_session

EXPENSIVE = "UNWIND range(1,10000000) AS i RETURN sum(i)"


class WorkloadProbe(Seam):
    def __init__(self, kit):
        super().__init__(kit)
        self.slow_read = False
        self.slow_write = False
        self.started = threading.Event()

    def execute(self, op, args, opid):
        # Inject real expensive native workload without changing the actual
        # production tool schemas, authorization, receipt or native pipeline.
        if op == "list_sources" and self.slow_read:
            self.started.set()
            self.k.q(EXPENSIVE)
        if op == "scan" and self.slow_write:
            with self.k.tx():
                self.k.q("CREATE (n:JConfig {id:'timeout-transaction-probe',value:$v})",
                         v=__import__('native_values').encode({"probe": True}))
                self.k.q(EXPENSIVE)
            raise AssertionError("workload was not interrupted")
        return super().execute(op, args, opid)


async def main():
    with tempfile.TemporaryDirectory() as folder:
        p = Path(folder); root = p / "originals"; root.mkdir()
        (root / 'source.md').write_text("# Original\n\nNative profile fixture.\n")
        k = Kit(p / "fixture.lbdb", root, "fixture", admin=True)
        try:
            with patch.dict(os.environ, {"JITK_LADYBUG_QUERY_TIMEOUT_MS": "50",
                                         "JITK_LADYBUG_QUERY_PROFILE": "1"}):
                with query_session() as session:
                    assert k.q("RETURN 42") == [[42]]
                    started = monotonic()
                    try:
                        k.q(EXPENSIVE)
                    except NativeQueryTimeout:
                        pass
                    else:
                        raise AssertionError("Actual native query did not interrupt")
                    elapsed = monotonic() - started
                    assert elapsed < 10, elapsed
                    assert k.q("RETURN 42") == [[42]], "connection didn't recover"
                    stats = session.snapshot()["groups"]["query"]
                    assert stats["queries"] == 3 and stats["timeouts"] == 1, stats
                    assert stats["native_summary_queries"] == 2 and stats["native_execute_ms"] > 0, stats
                    print("PASS: actual native interruption {:.3f}s with 50ms cooperative budget; query recovery; {}".format(elapsed, json.dumps(stats)), flush=True)
                seam = WorkloadProbe(k)
                seam.slow_read = True
                result = await seam.snapshot_sdk("list_sources", {"scope": seam.project()})
                assert result["outcome"] == "failed" and result["errors"][0]["code"] == "native_query_timeout", result
                assert result["data"]["native_query_profile"]["groups"]["query"]["timeouts"] == 1
                # A read interruption releases its reader and doesn't poison
                # the owner or another request/native connection.
                seam.slow_read = False
                got = await seam.snapshot_sdk("list_sources", {"scope": seam.project()})
                assert got["outcome"] == "completed", got
                assert "native_query_profile" in got["data"]
                assert seam.sdk_read_slots._value == 2
                print("PASS: typed timeout via real snapshot seam, permit released; subsequent native read completed", flush=True)
                seam.slow_write = True
                args = {"scope": seam.project(), "sources": ["source.md"], "request_id": "timeout-write-probe"}
                uncertain = await seam.invoke_sdk("scan", args)
                assert uncertain["outcome"] == "unknown" and uncertain["operation_id"] == args["request_id"], uncertain
                assert uncertain["errors"][0]["code"] == "unknown_outcome"
                assert not k.q("MATCH (n:JConfig {id:'timeout-transaction-probe'}) RETURN n.id"), "transaction was not rolled back"
                receipt = seam.request(args["request_id"])
                assert receipt["state"] == "pending" and not receipt.get("result"), receipt
                poll = await seam.invoke_sdk("status", {"scope": seam.project(), "operation_id": args["request_id"]})
                assert poll["data"]["status"]["state"] == "unknown", poll
                assert (await seam.invoke_sdk("scan", args))["outcome"] == "unknown", "uncertain write replayed"
                print("PASS: native interruption rolled back active write transaction; pending durable intent preserved, status and replay unknown", flush=True)
            with patch.dict(os.environ, {"JITK_LADYBUG_QUERY_TIMEOUT_MS": "60000",
                                         "JITK_LADYBUG_QUERY_PROFILE": "1"}):
                # A real slow read with a long timeout is cancelled by the
                # caller. No late interrupt may hit a new read.
                seam.slow_read = True
                seam.started.clear()
                start = monotonic()
                slow = asyncio.create_task(seam.snapshot_sdk("list_sources", {"scope": seam.project()}))
                assert await asyncio.to_thread(seam.started.wait, 3)
                slow.cancel()
                slow.cancel()
                try:
                    await slow
                except asyncio.CancelledError:
                    pass
                else:
                    raise AssertionError("client cancellation lost")
                elapsed = monotonic() - start
                assert elapsed < 5 and seam.sdk_read_slots._value == 2, elapsed
                seam.slow_read = seam.slow_write = False
                got = await seam.snapshot_sdk("list_sources", {"scope": seam.project()})
                assert got["outcome"] == "completed", got
                # Repeat the actual native COPY-bearing scan while opted in.
                # Diagnostic output must not change exact acknowledgement.
                args["request_id"] = "known-normal-write"
                done = await seam.invoke_sdk("scan", args)
                assert done["outcome"] == "completed", done
                replay = await seam.invoke_sdk("scan", args)
                assert done == replay, (done, replay)
                print(f"PASS: client read cancellation in {elapsed:.3f}s; no leaked permit; later real extractor/COPY scan and identical receipt replay", flush=True)
        finally:
            k.close()


if __name__ == "__main__":
    asyncio.run(main())
