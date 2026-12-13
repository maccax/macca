---
name: Unnamed_14861
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_14861

Submits four values to a managed request and returns a 64-bit result. Its lifetime is unresolved.

```lua
Unnamed_14861(mode: integer, amount: integer, context: int64, flags: integer): int64
```

## Parameters

- `mode` (integer): Selects the processing mode. Signed 32-bit input. Its valid application range is unresolved. Observed values (1, 2, 3).
- `amount` (integer): Amount supplied to the component. Signed 32-bit input. Its valid application range is unresolved. Observed values (0, 2000, 500, 300, 1000).
- `context` (int64): Eight-byte input. Its encoding is unresolved.
- `flags` (integer): Option bits passed to the operation. Their complete mapping is unresolved. Observed values (0x8000002E).

## Returns

64-bit result.

Nobody knows its real name yet: `Unnamed_14861` is a placeholder. An idea? Open an issue.
