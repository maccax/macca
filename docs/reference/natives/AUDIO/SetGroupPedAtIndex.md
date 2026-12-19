---
name: SetGroupPedAtIndex
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SetGroupPedAtIndex

Associates a ped with an indexed entry of a resolved group. The exact group type is unresolved.

```lua
SetGroupPedAtIndex(group: bytes[16], slotIndex: integer, ped: Ped): void
```

## Parameters

- `group` (bytes[16]): Inline 16-byte record. The internal layout is unresolved.
- `slotIndex` (integer): Selects the slot in the collection. Signed 32-bit input. Its valid application range is unresolved.
- `ped` (Ped): Ped receiving the operation.

## Returns

No return value.
