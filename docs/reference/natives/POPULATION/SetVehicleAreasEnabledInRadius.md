---
name: SetVehicleAreasEnabledInRadius
kind: native
category: POPULATION
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleAreasEnabledInRadius(GetEntityCoords(PlayerPedId()), 1.0, true)
```
