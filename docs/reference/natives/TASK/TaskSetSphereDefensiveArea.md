---
name: TaskSetSphereDefensiveArea
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskSetSphereDefensiveArea

Sets a spherical defensive area for the ped.

```lua
TaskSetSphereDefensiveArea(ped: Ped, position: vector3, radius: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in world distance units.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskSetSphereDefensiveArea(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0)
```
