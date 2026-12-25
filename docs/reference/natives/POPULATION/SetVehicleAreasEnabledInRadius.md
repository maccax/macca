---
name: SetVehicleAreasEnabledInRadius
kind: native
category: POPULATION
status: experimental
confidence: strong
---

# SetVehicleAreasEnabledInRadius

Requests activation or deactivation of vehicle areas around the point.

```lua
SetVehicleAreasEnabledInRadius(position: vector3, radius: number, enabled: boolean): void
```

## Parameters

- `position` (vector3): Reference position in world coordinates.
- `radius` (number): Positive selection radius.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetVehicleAreasEnabledInRadius(GetEntityCoords(PlayerPedId()), 1.0, true)
```
