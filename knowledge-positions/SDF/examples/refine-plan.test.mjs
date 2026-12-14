import test from "node:test";
import assert from "node:assert/strict";
import { refinePlan } from "./refine-plan.mjs";

const initial = (ready = false) => ({ state: { changes: [], completed: ["valid work"] }, ready, again: true });
function fixture({ readyAt = Infinity, stopAt = Infinity, budget = 3 } = {}) {
  const calls = [];
  const host = {
    canSpend: (_, level) => level <= budget,
    inquire: (state, { question, level }) => {
      assert.match(question, /knowledge from other domains/);
      assert.equal(state.changes.length, level - 1);
      calls.push(level);
      return level;
    },
    assess: (previous, level) => ({
      state: { ...previous.state, changes: [...previous.state.changes, level] },
      ready: level >= readyAt,
      again: level < stopAt,
      reason: level >= readyAt ? "ready" : "not yet ready"
    })
  };
  return { host, calls };
}
test("explicit elicitation on an invoked method; return after sufficient first pass", async () => {
  const { host, calls } = fixture({ readyAt: 1 });
  const r = await refinePlan(initial(true), host);
  assert.deepEqual(calls, [1]);
  assert.equal(r.ready, true);
  assert.equal(r.levels, 1);
  assert.equal(r.stopReason, "ready");
});
test("reapply to revised state, retain valid work, stop early", async () => {
  const { host, calls } = fixture({ readyAt: 2 });
  const r = await refinePlan(initial(), host);
  assert.deepEqual(calls, [1, 2]);
  assert.deepEqual(r.state.completed, ["valid work"]);
  assert.deepEqual(r.state.changes, [1, 2]);
  assert.equal(r.ready, true);
  assert.equal(r.stopReason, "ready");
});
test("three-level ceiling does not convert unresolved work to success", async () => {
  const { host, calls } = fixture();
  const r = await refinePlan(initial(), host);
  assert.deepEqual(calls, [1, 2, 3]);
  assert.equal(r.ready, false);
  assert.equal(r.levels, 3);
  assert.equal(r.stopReason, "depth");
});
test("no useful further inquiry stops without false success", async () => {
  const { host, calls } = fixture({ stopAt: 1 });
  const r = await refinePlan(initial(), host);
  assert.deepEqual(calls, [1]);
  assert.equal(r.ready, false);
  assert.equal(r.stopReason, "no-further-value");
});
test("no budget means no invocation", async () => {
  const { host, calls } = fixture({ budget: 0 });
  const r = await refinePlan(initial(), host);
  assert.deepEqual(calls, []);
  assert.equal(r.levels, 0);
  assert.equal(r.ready, false);
  assert.equal(r.stopReason, "budget");
});
test("remaining budget limits later refinement", async () => {
  const { host, calls } = fixture({ budget: 1 });
  const r = await refinePlan(initial(), host);
  assert.deepEqual(calls, [1]);
  assert.equal(r.levels, 1);
  assert.equal(r.ready, false);
  assert.equal(r.stopReason, "budget");
});
test("budget stop preserves an already adequate plan", async () => {
  const { host, calls } = fixture({ budget: 0 });
  const r = await refinePlan(initial(true), host);
  assert.deepEqual(calls, []);
  assert.equal(r.ready, true);
  assert.equal(r.stopReason, "budget");
});
test("a real host failure propagates rather than becoming an invented result", async () => {
  const { host } = fixture();
  host.inquire = () => { throw new Error("source unavailable"); };
  await assert.rejects(refinePlan(initial(), host), /source unavailable/);
});
