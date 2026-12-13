---
name: SetAllVehicleGeneratorsActiveInArea
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetAllVehicleGeneratorsActiveInArea

Enables or disables vehicle generators in the box between two world positions.

```lua
SetAllVehicleGeneratorsActiveInArea(minCorner: vector3, maxCorner: vector3, enabled: boolean): void
```

## Parameters

- `minCorner` (vector3): First corner of the axis-aligned world box.
- `maxCorner` (vector3): Opposite corner of the world box.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local p = GetEntityCoords(PlayerPedId())
local d = vector3(10, 10, 3)
SetAllVehicleGeneratorsActiveInArea(p - d, p + d, true)
```

See also: SetVehicleGeneratorsActiveForRegion, RemoveVehicleGeneratorsInRegion
