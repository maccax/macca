---
name: Unnamed_15482
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_15482

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a script-context entry and processes the supplied descriptor. Returns a condition derived from the lookup and processing flags.

```lua
Unnamed_15482(firstId: integer, secondId: integer, descriptor: input pointer): boolean
```

## Parameters

- `firstId` (integer): Signed 32-bit integer in position 1. What exactly it is for is not known yet.
- `secondId` (integer): Signed 32-bit integer in position 2. What exactly it is for is not known yet.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 8 bytes from the base.

## Returns

Boolean. Returns a condition derived from the lookup and processing flags.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: GetIdOfThisThread

Nobody knows its real name yet: `Unnamed_15482` is a placeholder. An idea? Open an issue.
