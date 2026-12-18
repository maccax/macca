---
name: GetClosestVehicle
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# GetClosestVehicle

Finds a vehicle near a world position using the model and search filters.

```lua
GetClosestVehicle(position: vector3, radius: number, modelId: int64, searchFlags: uint32): Vehicle
```

## Parameters

- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in world distance units.
- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.
- `searchFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.

## Returns

The vehicle found by the search, or an empty reference.

## Notes

Client only. Model 0 means any model. Seen in game on 18/12/2026: flags 70 find a car with a driver in it; the other bits remain unconfirmed.

## Example

```lua
local p = GetEntityCoords(PlayerPedId())
local car = GetClosestVehicle(p, 8.0, 0, 70)
```
