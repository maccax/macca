---
name: RemoveAmbientPopulationRestrictionsInRadius
kind: native
category: POPULATION
status: experimental
confidence: strong
---

# RemoveAmbientPopulationRestrictionsInRadius

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- mode: restriction mode, 2 and 3 observed
RemoveAmbientPopulationRestrictionsInRadius(mode, GetEntityCoords(PlayerPedId()), 1.0)
```
