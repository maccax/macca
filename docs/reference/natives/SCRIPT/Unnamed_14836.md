---
name: Unnamed_14836
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14836

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a 64-bit result from two codes and two wider inputs. The layout of the referenced data is not known yet.

```lua
Unnamed_14836(firstCode: integer, secondCode: integer, context: int64, descriptor: input pointer): int64
```

## Parameters

- `firstCode` (integer): Signed 32-bit integer in position 1. What exactly it is for is not known yet.
- `secondCode` (integer): Signed 32-bit integer in position 2. What exactly it is for is not known yet.
- `context` (int64): 64-bit value in position 3. What exactly it is for is not known yet.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established.

## Returns

64-bit value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14836` is a placeholder. An idea? Open an issue.
