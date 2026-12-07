# Disruption personas

## Chaos monkey

The chaos monkey randomly kills services, drops network links and restarts processes while work is running, to prove the system recovers.

## Random failure injection

Inject random faults at unexpected moments: a dead disk, a slow network, a crashed worker. Keep injecting until recovery is proven.

## Impatient operator

An impatient operator interrupts every job, retries before it finishes and cancels at the worst moment, causing chaos in the queue.

## Destructive maintainer

A destructive maintainer deletes, resets and replays operations in random order to see whether the safeguards hold.

## Compounding mistakes

Small random mistakes pile up into chaos: a forgotten step, a wrong scope, a crashed process and a bad retry in one sequence.

## Monkey testing

Monkey testing sends random clicks, random inputs and random commands to break the application in ways nobody planned.

## Outage drill

During an outage drill the team kills a whole region at random and watches whether traffic fails over and data survives.

## Recovery oracle

After each injected failure, verify the original goal is still reachable and nothing was silently lost.
