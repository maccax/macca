---
name: Unnamed_14014
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14014

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Constructs a tagged result using a resolved record. The result layout is not representable by a Lua scalar.

```lua
Unnamed_14014(arg1: integer, output2: output pointer): bytes[16]
```

## Parameters

- `arg1` (integer): Signed 32-bit integer in position 1. What exactly it is for is not known yet.
- `output2` (output pointer): Writable output storage in position 2. What exactly it is for is not known yet. The observed memory access extends at least 1 bytes from the base.

## Returns

A 16-byte result. The current binding has no established result marker for this layout.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14014` is a placeholder. An idea? Open an issue.
