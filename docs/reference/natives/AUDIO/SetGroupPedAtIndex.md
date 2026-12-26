---
name: SetGroupPedAtIndex
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SetGroupPedAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Associates a ped with an indexed entry of a resolved group. The exact group type is not known yet.

```lua
SetGroupPedAtIndex(group: bytes[16], slotIndex: integer, ped: Ped): void
```

## Parameters

- `group` (bytes[16]): Inline 16-byte record. How it is laid out inside is not known yet.
- `slotIndex` (integer): Selects the slot in the collection. Signed 32-bit input. Which values are valid is not known yet.
- `ped` (Ped): Ped receiving the operation.

## Returns

No return value.
