---
name: DeactivateScenarioPointsInArea
kind: native
category: TASK
status: stable
confidence: verified
---

# DeactivateScenarioPointsInArea

Deactivates scenario points around a world position.

```lua
DeactivateScenarioPointsInArea(center: vector3, extent: number): void
```

## Parameters

- `center` (vector3): World position at the center of the affected area.
- `extent` (number): Distance applied along each axis in world units. The selection shape is not confirmed yet.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local center = GetEntityCoords(PlayerPedId())
DeactivateScenarioPointsInArea(center, 5.0)
```

See also: DeactivateScenarioPointsInVolume, SetScenarioPointActive
