---
name: Unnamed_14330
kind: native
category: PED
status: experimental
confidence: guess
---

# Unnamed_14330

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Runs a ped-related spatial query with a descriptor, a floating-point value and options. The buffer contract is not known yet.

```lua
Unnamed_14330(arg1: unknown, ped: Ped, data3: bytes[16], value4: number, value5: integer, enabled6: boolean, enabled7: boolean, value8: int64): boolean
```

## Parameters

- `arg1` (unknown): Argument layout not known yet.
- `ped` (Ped): Ped receiving the operation.
- `data3` (bytes[16]): Inline 16-byte record. How it is laid out inside is not known yet.
- `value4` (number): Single-precision input. Units and limits are not known yet. Seen in the game: 0.
- `value5` (integer): Signed 32-bit input. Which values are valid is not known yet. Seen in the game: 7, 16.
- `enabled6` (boolean): Switch accepting true or false. Seen in the game: 0.
- `enabled7` (boolean): Switch accepting true or false. Seen in the game: 1, 0.
- `value8` (int64): Eight-byte input. Its encoding is not known yet. Seen in the game: 0.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14330` is a placeholder. An idea? Open an issue.
