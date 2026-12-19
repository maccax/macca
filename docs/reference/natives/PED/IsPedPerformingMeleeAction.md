---
name: IsPedPerformingMeleeAction
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedPerformingMeleeAction

Checks the current melee action by hash, or by matching any requested action bit when the hash is zero.

```lua
IsPedPerformingMeleeAction(ped: Ped, actionMask: uint32, actionHash: Hash = 0): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `actionMask` (uint32): Melee-action bit mask used when actionHash is zero. Recognised tests include bits 0, 2, 3, 4, 5, 9, 10, 12 and 13. Bit 15 accepts any active action. Observed values include 1, 8.
- `actionHash` (Hash): Exact melee-action identifier. A nonzero value takes priority over the mask. Observed values include 0x00000000.

## Returns

true if the current melee action matches the hash or one of the requested action bits.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedPerformingMeleeAction(PlayerPedId(), 0))
```

See also: DoesEntityExist, IsEntityAPed
