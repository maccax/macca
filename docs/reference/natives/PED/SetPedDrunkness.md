---
name: SetPedDrunkness
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedDrunkness

Sets the ped's drunken movement state and level.

```lua
SetPedDrunkness(ped: Ped, enabled: boolean = true, drunkness: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include true.
- `drunkness` (number): Strength of the drunken movement effect. Scale limits are unconfirmed. Observed values include 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDrunkness(PlayerPedId())
```

See also: IsPedDrunk
