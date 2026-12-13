---
name: AddFleeTargetCoords
kind: native
category: TASK
status: experimental
confidence: probable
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

Client only.
