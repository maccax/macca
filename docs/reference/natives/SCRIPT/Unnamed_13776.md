---
name: Unnamed_13776
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_13776

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies descriptor data into a queued command associated with its owner.

```lua
Unnamed_13776(value: int64, descriptor: input pointer, owner: integer): void
```

## Parameters

- `value` (int64): 64-bit value in position 1. What exactly it is for is not known yet.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 20 bytes from the base.
- `owner` (integer): Reference to the owner considered by the operation.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13776` is a placeholder. An idea? Open an issue.
