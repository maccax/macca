---
name: Unnamed_14341
kind: native
category: TASK
status: experimental
confidence: guess
---

# Unnamed_14341

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Prepares a ped task using two descriptors and several options. The descriptor layouts are not known yet.

```lua
Unnamed_14341(ped: Ped, firstDescriptor: input pointer, secondDescriptor: input pointer, mode: integer, enabled: boolean, option: integer): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `firstDescriptor` (input pointer): Caller-owned input storage in position 2. What exactly it is for is not known yet. The observed memory access extends at least 116 bytes from the base.
- `secondDescriptor` (input pointer): Caller-owned input storage in position 3. What exactly it is for is not known yet. The observed memory access extends at least 58 bytes from the base.
- `mode` (integer): Processing mode. The full mapping is not confirmed yet.
- `enabled` (boolean): Switch passed to the operation.
- `option` (integer): Signed 32-bit integer in position 6. What exactly it is for is not known yet.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14341` is a placeholder. An idea? Open an issue.
