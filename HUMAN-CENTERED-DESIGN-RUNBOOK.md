---
type: Guide
title: Human-centered design skills runbook
description: Prepare and execute the human-centered design and operational-readiness skills.
tags: [human-centered-design, skills, runbook]
status: draft
sources:
  - title: Original repository README
    resource: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6316e70a5939f41fa7f5de288d431b58a7dfc0fb/README.md
x-repo-knowledge:
  schema_version: 1
  profile: guide
  topics: [mission, operational readiness, red-team]
  aliases: []
---

# Human-centered design skills runbook

**TL;DR:** Use these skills to determine whether your AI-built product actually works for humans—not merely whether its code works. Establish your product's mission and intended user outcomes, then use the two complementary testing skills to evaluate human usability and operational readiness.

## What you need

- A GPT (Claude, Copilot, ChatGPT, etc.) that is neither the system under test nor your AI-enabled IDE.
- The repository's [mission generator](mission-generator.md) (called **mission-creater** in the original README) and [lexicon](lexicon.md).
- An AI-enabled IDE or assistant to execute the skills.

## Step 1 — Create the mission statement

1. Discuss your product's mission with the GPT. Keep it tight: no more than three Twitter lines.
2. Ask the GPT to use the mission by supplying the mission-creater text. Alternatively, configure it beforehand as a Gem, project instruction or GPT.
3. Produce two files, `MISSION.MD` and `USER_OUTCOMES.md` (if using it as a skill), **and** text to copy into user outcomes.
4. Review the output.
5. Place `USER_OUTCOMES.md` in your project's root directory. Create it if it is not already there.

**Output discrepancy:** The original README specifies both file outputs and copyable text, while the current mission generator explicitly declares only `MISSION.md`. Preserve the original requirement; the executable skill instructions have not been changed to resolve this discrepancy.

## Step 2 — Load the initial files

1. Place `lexicon.md` from this repository in the root of your project.
2. Load the skills in your IDE, ask your IDE to load them, or proceed directly to using them.

## Step 3 — Use the skills

Trigger the chosen skill within your IDE (`/` for Google Antigravity or `$` for Codex), or ask your AI to scan `lexicon.md` and execute the chosen skill.

| Skill | Test | Purpose |
| --- | --- | --- |
| Human Centric Design | Red-Team | Test for broken or nonworking code that affects humans or their ability to debug it. |
| Human Operational Design (Human-Experience-Design) | Operational-readiness-test | Test conditions in and around the code and its execution that affect the human experience. |

## Verify readiness

Confirm that the mission and user outcomes have been reviewed, `USER_OUTCOMES.md` and `lexicon.md` are in the project root, and the chosen skill can be triggered. The intended operational state is the ability to run the red-team or operational-readiness test; this runbook does not establish that a particular test has passed.

## Source and classification

The original workflow and its Focus: Human_Centered_AI and Format: Skills classifications are preserved from the [original repository README](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6316e70a5939f41fa7f5de288d431b58a7dfc0fb/README.md). The original badges linked to the [repository](https://github.com/l00p3rl00p/barely-passable-ai-stuff).
