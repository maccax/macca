---
name: Unnamed_14276
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# Unnamed_14276

Queues an object-related script task using a model, placement data, options and an owner token. Returns a task result.

```lua
Unnamed_14276(modelId: int64, placement: bytes[16], firstOption: boolean, secondOption: boolean, thirdOption: boolean, mode: integer, context: int64, taskToken: uint32): int64
```

## Parameters

- `modelId` (int64): Model identifier used by this operation. Eight-byte input. Its encoding is unresolved.
- `placement` (bytes[16]): Inline 16-byte record. The internal layout is unresolved.
- `firstOption` (boolean): Switch accepting true or false.
- `secondOption` (boolean): Switch accepting true or false.
- `thirdOption` (boolean): Switch accepting true or false.
- `mode` (integer): Selects the processing mode. Signed 32-bit input. Its valid application range is unresolved.
- `context` (int64): Eight-byte input. Its encoding is unresolved.
- `taskToken` (uint32): Token supplied by the owning script task. Observed values (1443).

## Returns

Returns a task result.

## Notes

Requires the owning script task context and a valid token.

Nobody knows its real name yet: `Unnamed_14276` is a placeholder. An idea? Open an issue.
