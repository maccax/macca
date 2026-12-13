---
name: Unnamed_13571
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# Unnamed_13571

Tries to obtain a linked entity and associated data through two outputs.

```lua
Unnamed_13571(recordRef: bytes[16], entityOutput: output pointer, detailOutput: output pointer): boolean
```

## Parameters

- `recordRef` (bytes[16]): Binary record reference supplied by its owning system.
- `entityOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `detailOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_13571` is a placeholder. An idea? Open an issue.
