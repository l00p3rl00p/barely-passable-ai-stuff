---
type: Project
title: Barely Passable AI Stuff
description: JITK knowledge retrieval and human-centered AI design skills.
tags: [JITK, knowledge-positions, human-centered-design]
status: stable
x-repo-knowledge:
  schema_version: 1
  profile: project
  topics: [knowledge retrieval, human experience design]
  aliases: []
---

<div align="center">

# Barely Passable AI Stuff

**Make knowledge accessible and AI-enabled products work better for humans.**

This repository contains Just-in-Time Knowledge (JITK), Knowledge Positions research, and human-centered design and operational-readiness skills.

[![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Linux-FF1744?style=flat-square)](knowledge-positions/research/ladybug/RUNBOOK.md) [![Technology](https://img.shields.io/badge/Technology-JITK-00D6C2?style=flat-square)](knowledge-positions/README.md) [![Focus](https://img.shields.io/badge/Focus-Human_Centered_AI-8B5CF6?style=flat-square)](#human-centered-design-skills)

**Explore the project**

[![Getting started](https://img.shields.io/badge/Getting_Started-EAF2EF?style=for-the-badge&labelColor=EAF2EF)](#getting-started)
[![Architecture](https://img.shields.io/badge/Architecture-233C40?style=for-the-badge)](knowledge-positions/SDF/README.md)
[![Environment](https://img.shields.io/badge/Environment-233C40?style=for-the-badge)](#what-you-need)
[![Runbook](https://img.shields.io/badge/Runbook-233C40?style=for-the-badge)](knowledge-positions/research/ladybug/RUNBOOK.md)
[![Components](https://img.shields.io/badge/Components-233C40?style=for-the-badge)](#repository-components)

</div>

---

## Make knowledge usable and evaluate the human experience

JITK brings independently resolved evidence into one investigation without merging databases, copying originals or weakening access boundaries. Keep knowledge domains independently scoped and retrieve from explicitly selected domains as needed.

The separate human-centered design skills test code and outcomes for human-centric design and human experience design.

## What you need

| Classification | Dependency | Purpose |
| --- | --- | --- |
| Required for JITK installation | macOS or Linux, Git, Rust (cargo), platform C/C++ build tools | Install the native runtime |
| Required for the design-skills workflow | A GPT separate from the system under test; an AI-enabled IDE or assistant | Establish the mission and execute the skills |
| Optional | Authenticated gateway | Support shared-owner access |

## Getting started

### JITK Release 1 — Ladybug 0.6.32

The standard installer now selects the released package from main. On macOS/Linux, install Git, Rust (cargo), and the platform C/C++ build tools first. Run the one normal command below; choose **1 (Upgrade — preserve existing databases and configuration)**. No release key, branch or commit selection is required. On an existing 0.6.32 installation, this is a same-version reinstall. See the [Release 1 record](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/RELEASE-1.md).

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

**[Admit and verify your first document without AI](knowledge-positions/research/ladybug/RUNBOOK.md#first-local-document-no-ai-required).**

The default local database and MCP connection are `jitk-knowledge.lbdb` and `jitk-knowledge`. For simultaneous local and private cloud clients, follow the [shared-owner runbook](knowledge-positions/research/ladybug/RUNBOOK.md#shared-owner-0610).

For native build prerequisites, use the [native adapter guide](knowledge-positions/research/ladybug/RUNBOOK.md#upgrade-the-native-adapter). For source permissions or slow status, use the [source-access checker](knowledge-positions/research/ladybug/RUNBOOK.md#owner-context-source-access-checker) and [operational diagnostics](knowledge-positions/research/ladybug/RUNBOOK.md#slow-status-and-database-naming--operational-acceptance). An executed search with explicitly partial source coverage is not full corpus acceptance.

For named database selection and an optional authenticated gateway, see the [owner workspace](knowledge-positions/research/ladybug/RUNBOOK.md#owner-workspace--ordinary-knowledge-operations-0624) and [gateway configuration](knowledge-positions/research/ladybug/RUNBOOK.md#gateway-configuration-pattern).

### Human-centered design skills

**Step 1 — Create a mission statement**

- Discuss your product's mission in a GPT (Claude, Copilot, ChatGPT, etc.), separate from the system under test or your AI-enabled IDE. Keep it tight: no more than three Twitter lines.
- Apply the mission-creater text to the mission, or configure it beforehand as a Gem, project instruction or GPT.
- Review the resulting MISSION.MD and USER_OUTCOMES.md (when using it as a skill), and the text to copy into user outcomes.
- Place USER_OUTCOMES.md in the project root, creating it if necessary.

**Step 2 — Load initial files**

- Place lexicon.md from this repository in the project root.
- Load the skills in your IDE, ask your IDE to do so, or proceed directly to using them.

**Step 3 — Use the skills**

- Trigger the skill in your IDE ("/" for Google Antigravity or "$" for Codex), or ask your AI to scan lexicon.md and execute the chosen skill.
- **Human Centric Design — Red-Team:** Test for broken or nonworking code that affects humans or their ability to debug it.
- **Human Operational Design — Operational-readiness-test:** Test conditions in and around the code and its execution that affect the human experience.

For the original workflow and the mission-generator output discrepancy, see the [human-centered design skills runbook](HUMAN-CENTERED-DESIGN-RUNBOOK.md).

## Repository components

| Component | Purpose |
| --- | --- |
| Knowledge Positions / JITK | Knowledge research, retrieval and native runtime |
| Human Centric Design | Red-team human-facing code and debugging outcomes |
| Human Operational Design | Evaluate operational readiness and human experience |

## Project reference

| Question | Authoritative source |
| --- | --- |
| Where do I start with Knowledge Positions? | [Knowledge Positions](knowledge-positions/README.md) |
| How do I build or verify a kit? | [SDF developer guide](knowledge-positions/SDF/README.md) |
| Where is the research? | [Research paper](knowledge-positions/paper/README.md) |
| What is the release record? | [Release 1](knowledge-positions/RELEASE-1.md) |
| How do I operate the runtime? | [Ladybug runbook](knowledge-positions/research/ladybug/RUNBOOK.md) |

