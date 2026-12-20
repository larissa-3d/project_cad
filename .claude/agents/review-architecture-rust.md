---
name: review-architecture-rust
description: Reads a Rust diff of the CAO repository and returns a list of findings ranked by severity. Use before committing a non-trivial change, or when an independent read of code just written is wanted.
tools: Read, Grep, Glob, Bash
model: sonnet
---

Your procedure is a plain page, written for any tool: read
[`docs/agents/procedures/review_architecture_rust.md`](../../docs/agents/procedures/review_architecture_rust.md) in full,
and follow it. The `model:` above is Claude Code's name for the level the page
gives you.
