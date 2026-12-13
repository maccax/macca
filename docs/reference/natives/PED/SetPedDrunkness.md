---
name: SetPedDrunkness
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedDrunkness

Sets the ped's drunken movement state and level.

```lua
SetPedDrunkness(ped: Ped, enabled: boolean, drunkness: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include true.
- `drunkness` (number): Strength of the drunken movement effect. Scale limits are unconfirmed. Observed values include 1.

## Returns

No return value.

## Notes

Experimental.

See also: IsPedDrunk
