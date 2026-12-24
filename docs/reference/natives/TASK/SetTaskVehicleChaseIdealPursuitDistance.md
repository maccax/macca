---
name: SetTaskVehicleChaseIdealPursuitDistance
kind: native
category: TASK
status: stable
confidence: strong
---

# SetTaskVehicleChaseIdealPursuitDistance

Changes the driver's desired pursuit distance.

```lua
SetTaskVehicleChaseIdealPursuitDistance(ped: Ped, distance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `distance` (number): Distance requested by the operation, in world distance units. Observed values include 25.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetTaskVehicleChaseIdealPursuitDistance(PlayerPedId(), 25.0)
```
