---
name: Unnamed_15156
kind: native
category: GRAPHICS
status: experimental
confidence: guess
---

# Unnamed_15156

Builds a context-dependent record using a source and a descriptor. Returns a 64-bit value, with zero on a failure path. Ownership of the result is unresolved.

```lua
Unnamed_15156(contextId: integer, source: input pointer, mode: integer, descriptor: input pointer): int64
```

## Parameters

- `contextId` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `source` (input pointer): Caller-owned input storage in position 2. Its exact role is unresolved.
- `mode` (integer): Processing mode. The full mapping is unconfirmed.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 8 bytes from the base. Observed values (0).

## Returns

64-bit value. Returns a 64-bit value, with zero on a failure path.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15156` is a placeholder. An idea? Open an issue.
