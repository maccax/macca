---
name: RemoveAmbientPopulationRestrictionsInRadius
kind: native
category: POPULATION
status: stable
confidence: strong
---

# RemoveAmbientPopulationRestrictionsInRadius

Requests removal of nearby population restrictions for the selected mode.

```lua
RemoveAmbientPopulationRestrictionsInRadius(mode: integer, position: vector3, radius: number): void
```

## Parameters

- `mode` (integer): Restriction mode, 2 and 3 observed.
- `position` (vector3): Reference position in world coordinates.
- `radius` (number): Nonnegative radius of the affected area.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAmbientPopulationRestrictionsInRadius(0, GetEntityCoords(PlayerPedId()), 1.0)
```
