---
name: Unnamed_13769
kind: native
category: TASK
status: experimental
confidence: strong
---

# Unnamed_13769

Tries to copy a 48-byte result into caller-owned storage for the selected pair of identifiers.

```lua
Unnamed_13769(firstKey: integer, secondKey: integer, result: output pointer): boolean
```

## Parameters

- `firstKey` (integer): First matching key.
- `secondKey` (integer): Second matching key.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_13769` is a placeholder. An idea? Open an issue.
