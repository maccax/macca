---
name: Unnamed_15156
kind: native
category: GRAPHICS
status: experimental
confidence: guess
---

# Unnamed_15156

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a context-dependent record using a source and a descriptor. Returns a 64-bit value, with zero on a failure path. Ownership of the result is not known yet.

```lua
Unnamed_15156(contextId: integer, source: input pointer, mode: integer, descriptor: input pointer): int64
```

## Parameters

- `contextId` (integer): Signed 32-bit integer in position 1. What exactly it is for is not known yet.
- `source` (input pointer): Caller-owned input storage in position 2. What exactly it is for is not known yet.
- `mode` (integer): Processing mode. The full mapping is not confirmed yet.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 8 bytes from the base. Seen in the game: 0.

## Returns

64-bit value. Returns a 64-bit value, with zero on a failure path.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15156` is a placeholder. An idea? Open an issue.
