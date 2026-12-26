---
name: GetClosestVehicleByFrontPoint
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetClosestVehicleByFrontPoint

Finds the closest vehicle by its front point while excluding one vehicle.

```lua
GetClosestVehicleByFrontPoint(position: vector3, radius: number, modelId: int64, searchFlags: uint32, exclude: Entity): Entity
```

## Parameters

- `position` (vector3): The point to search from.
- `radius` (number): The search radius in metres.
- `modelId` (int64): 0 for every model.
- `searchFlags` (uint32): Pass 70.
- `exclude` (Entity): A vehicle to leave out, or 0.

## Returns

The vehicle with the nearest front point, excluding the specified vehicle.

## Notes

Client only. Checked in game on 22/12/2026: the closest car with flags 70, and nothing when it is left out.

## Example

```lua
local car = GetClosestVehicleByFrontPoint(GetEntityCoords(PlayerPedId()), 10.0, 0, 70, 0)
if car ~= 0 then print('the front of this one is the closest:', car) end
```

See also: GetClosestVehicleByRearPoint, GetClosestVehicleInSphere, GetClosestVehicle
