---
name: AddFleeTargetCoords
kind: native
category: TASK
status: stable
confidence: strong
---

# AddFleeTargetCoords

Adds a world position to the ped's flee targets.

```lua
AddFleeTargetCoords(ped: Ped, position: vector3, distance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `distance` (number): Distance requested by the operation, in world distance units.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddFleeTargetCoords(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0)
```
