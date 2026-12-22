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
GetClosestVehicle(position: vector3, radius: number, modelId: Model, searchFlags: uint32): Vehicle
```

## Parameters

- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in world distance units.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `searchFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.

## Returns

The vehicle found by the search, or an empty reference.

## Notes

Client only. Model 0 means any model. Seen in game: searchFlags 2 finds a parked, empty car, and 70 one with a driver too; 0 finds nothing. The other bits remain unconfirmed.

## Example

```lua
local p = GetEntityCoords(PlayerPedId())
local car = GetClosestVehicle(p, 8.0, 0, 70)
```
