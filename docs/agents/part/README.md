# larissa_part

The application layer: the document, its history and the persistence of a part,
and the operations on a part: extrusion, blending, cutting, revolution,
sections, dimensioning, variables and formulas, and the library. It never
depends on a UI crate. It lives in `crates/part/`.

Back to the [index](../README.md).

## Subjects

- [`code_map.md`](code_map.md): read it when the work touches the history, an operation on a part, or the way a part is replayed.
- [`code_map_whose_work.md`](code_map_whose_work.md): read it when the work touches undo and redo between the user and a model, a model's task, or a name read after something is out.
- [`code_map_document_and_library.md`](code_map_document_and_library.md): read it when the work touches the document, a variable or a formula, a kept section, the library or a file port.

Read [`history.md`](../../history.md) when you need undo, the list of operations or the file format.
These pages are large: grep for a heading, then read that section only, never the page whole.

## What must not break

Read [`code-map.md`, The invariants](../../code-map.md#the-invariants), and the rules of
`architecture.rs` as [`AGENTS.md`](../../../AGENTS.md) states them.

## Where the nets are missing

Where the nets are missing: [`code-map.md`, What has no net](../../code-map.md#what-has-no-net); none of the files of this crate is listed there.
