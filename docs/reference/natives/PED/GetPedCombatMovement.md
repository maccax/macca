---
name: GetPedCombatMovement
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedCombatMovement

Returns the ped's combat movement mode.

```lua
GetPedCombatMovement(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's combat movement mode.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedCombatMovement(PlayerPedId()))
```

See also: SetPedCombatMovement
