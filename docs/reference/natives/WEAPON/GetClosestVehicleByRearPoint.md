---
name: GetClosestVehicleByRearPoint
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetClosestVehicleByRearPoint

Finds the closest vehicle by its rear point while excluding one vehicle.

```lua
GetClosestVehicleByRearPoint(position: vector3, radius: number, modelId: int64, searchFlags: uint32, exclude: Entity): Entity
```

## Parameters

- `position` (vector3): The point to search from.
- `radius` (number): The search radius in metres.
- `modelId` (int64): 0 for every model.
- `searchFlags` (uint32): Pass 70.
- `exclude` (Entity): A vehicle to leave out, or 0.

## Returns

The vehicle with the nearest rear point, excluding the specified vehicle.

## Notes

Client only. Checked in game on 22/12/2026: the closest car with flags 70.

## Example

```lua
-- The car whose boot is the closest.
local car = GetClosestVehicleByRearPoint(GetEntityCoords(PlayerPedId()), 5.0, 0, 70, 0)
if car ~= 0 then print('boot in reach:', car) end
```

See also: GetClosestVehicleByFrontPoint, GetClosestVehicleInSphere, GetClosestVehicle
