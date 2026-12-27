# Quick Start

**Contributing to JITK? Read the [contribution guide](CONTRIBUTING.md) first.**

## Looking for Knowledge Positions or JITK?

**JITK Release 1 — Ladybug 0.6.32.** The standard installer now selects the released package from main. On macOS/Linux, install Git, Rust (cargo), and the platform C/C++ build tools first. Run the one normal command below; choose **1 (Upgrade — preserve existing databases and configuration)**. No release key, branch or commit selection is required. On an existing 0.6.32 installation, this is a same-version reinstall. See the [Release 1 record](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/RELEASE-1.md).

This command installs the older Python server, which is not maintained on this branch. The Rust server is updated with [upgrade-q-jitk-workspace.sh](knowledge-positions/research/ladybug/runtime/upgrade-q-jitk-workspace.sh); see [Native Ladybug Rust deployment](AGENTS.md#native-ladybug-rust-deployment).

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

**[Admit and verify your first document without AI](knowledge-positions/research/ladybug/RUNBOOK.md#first-local-document-no-ai-required).**

The default local database and MCP connection are `jitk-knowledge.lbdb` and `jitk-knowledge`. For simultaneous local and private cloud clients, follow the [shared-owner runbook](knowledge-positions/research/ladybug/RUNBOOK.md#shared-owner-0610).

For native build prerequisites, use the [native adapter guide](knowledge-positions/research/ladybug/RUNBOOK.md#upgrade-the-native-adapter). For source permissions or slow status, use the [source-access checker](knowledge-positions/research/ladybug/RUNBOOK.md#owner-context-source-access-checker) and [operational diagnostics](knowledge-positions/research/ladybug/RUNBOOK.md#slow-status-and-database-naming--operational-acceptance). An executed search with explicitly partial source coverage is not full corpus acceptance.

Keep knowledge domains independently scoped and let the intelligence retrieve from the explicitly selected domains as needed. JITK can bring independently resolved evidence into one investigation without merging databases, copying originals or weakening their access boundaries. For named database selection and an optional authenticated gateway, see the [owner workspace](knowledge-positions/research/ladybug/RUNBOOK.md#owner-workspace--ordinary-knowledge-operations-0624) and [gateway configuration](knowledge-positions/research/ladybug/RUNBOOK.md#gateway-configuration-pattern).

Start at [Knowledge Positions](knowledge-positions/README.md). To build or verify a kit, go directly to the [SDF developer guide](knowledge-positions/SDF/README.md). To read the research, use [the paper](knowledge-positions/paper/README.md).

The material below is for the separate human-centered design skills in this repository.

[![Focus](https://img.shields.io/badge/Focus-Human_Centered_AI-8B5CF6?style=flat-square)](https://github.com/l00p3rl00p/barely-passable-ai-stuff) [![Format](https://img.shields.io/badge/Format-Skills-00D6C2?style=flat-square)](https://github.com/l00p3rl00p/barely-passable-ai-stuff)
These skills aim to test code and outcomes for human centric desin and human experience design
---
# How to use these skills together

**Step 1 - CREATE MISSION STATEMENT**: 

In any GPT (clause, co-pilot, chatgpt, etc - just not the thing your testing or your AI enabled IDE) 
  - FIRST:  have a converation about your PRODUCTS MISSION. It should come out to be fairly tight, no more then 3 twitter lines. 
  - SECOND: Ask your GPT to use that created mission by droppiing in the **mission-creater** text (alternatively you can make it a GEM or PROJECT instruction or GPT before)
    - Output two files: MISSION.MD and USER_OUTCOMES.md (if using as a skill) and text to copy into user outcomes.
    -   It's should be good but read it.
    -   Place if it's not there, create the USER_OUTCOMES.md file in your project's root directory.
   
**STEP 2 - LOAD INITAL FILES**:
- FIRST: Place lexicon.md (located in this repo) in the root of your project
- Load the SKILL(s) in your IDE (you can even ask your IDE to do it for you) OR Just go to use

**STEP 3 - USING the SKILLS**:
You are now ready to red-team (Human Centric Design) and Operational Readiness Test (Human-Experience-Design)
 - Either trigger the skill within your IDE ("/" for Google Antigravity or "$" for Codex ) or ask your <AI> look up to scan:lexicon.md  and then execute the chosen skill
   - **Human Centric Design:** Red-Team: This test for things that are broken or not working within the code that affects humans or their ability to debug it
   - **Human Operational Design:** Operational-readiness-test: This test for things in and around the code and executio that affects human experience

