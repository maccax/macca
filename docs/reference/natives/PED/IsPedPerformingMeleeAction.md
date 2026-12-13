---
name: IsPedPerformingMeleeAction
kind: native
category: PED
status: experimental
confidence: probable
---

# IsPedPerformingMeleeAction

Checks the current melee action by hash, or by matching any requested action bit when the hash is zero.

```lua
IsPedPerformingMeleeAction(ped: Ped, actionMask: uint32, actionHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `actionMask` (uint32): Melee-action bit mask used when actionHash is zero. Recognised tests include bits 0, 2, 3, 4, 5, 9, 10, 12 and 13. Bit 15 accepts any active action. Observed values include 1, 8.
- `actionHash` (Hash): Exact melee-action identifier. A nonzero value takes priority over the mask. Observed values include 0x00000000.

## Returns

true if the current melee action matches the hash or one of the requested action bits.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
