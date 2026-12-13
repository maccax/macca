---
name: Unnamed_14363
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_14363

Queues a script-owned request and returns its 64-bit task result. The owner context and request token must match.

```lua
Unnamed_14363(requestType: integer, first: bytes[16], second: bytes[16], option: boolean, context: int64, taskToken: uint32): int64
```

## Parameters

- `requestType` (integer): Selects the type of request. Signed 32-bit input. Its valid application range is unresolved.
- `first` (bytes[16]): Inline 16-byte record. The internal layout is unresolved.
- `second` (bytes[16]): Inline 16-byte record. The internal layout is unresolved.
- `option` (boolean): Selects an option of the operation.
- `context` (int64): Eight-byte input. Its encoding is unresolved.
- `taskToken` (uint32): Token supplied by the owning script task. Observed values (30751).

## Returns

64-bit result.

## Notes

Requires the owning script task context and a valid token.

Nobody knows its real name yet: `Unnamed_14363` is a placeholder. An idea? Open an issue.
