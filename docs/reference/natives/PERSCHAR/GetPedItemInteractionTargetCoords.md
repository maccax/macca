---
name: GetPedItemInteractionTargetCoords
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPedItemInteractionTargetCoords

Computes the target point of an item interaction. On an extended target the point can move with the ped. Writes only on success.

```lua
GetPedItemInteractionTargetCoords(ped: Ped, alternatePoint: boolean): (boolean, vector3)
```

## Parameters

- `ped` (Ped): Current ped handle.
- `alternatePoint` (boolean): False selects the first point definition and true selects the second.

## Returns

- `result` (boolean): Computes the target point of an item interaction. On an extended target the point can move with the ped. Writes only on success.
- `interactionPointOut` (vector3): Position on success. Reserve sixteen bytes aligned to sixteen.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, interactionPointOut = GetPedItemInteractionTargetCoords(PlayerPedId(), true)
print(result, interactionPointOut)
```
