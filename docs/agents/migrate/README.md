# larissa_migrate

The chain that brings a file written by an earlier version of the format to the
current one, step by step. It works on the document as a JSON value and knows
nothing of a part. It lives in `crates/migrate/`.

Back to the [index](../README.md).

## Subjects

No subject page yet: read the pages below, by part.

Until then, read [`history.md`](../../history.md) when you need the file format
and its versions. This page is large: grep for a heading, then read that
section only, never the page whole.

This crate has no map page: the old code map never had a row for it.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net); none of the files of this crate is listed there.
