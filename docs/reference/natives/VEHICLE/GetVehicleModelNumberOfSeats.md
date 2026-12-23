---
name: GetVehicleModelNumberOfSeats
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleModelNumberOfSeats

Gives the number of seats of a vehicle model.

```lua
GetVehicleModelNumberOfSeats(modelId: Model): integer
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

The number of seats, the driver included; 0 for a model that is not loaded, or not a vehicle.

## Notes

Client only. Load the model first: asked for the 327 vehicles at the start of the game on 23/12/2026, it gave 0 for the 207 that were not in memory. It can count more places than the seats people sit in: 7 for a sedan like the sultan. So do not deduce from it that a seat exists.

## Example

```lua
local model = GetHashKey('sultan')
RequestModel(model)
while not HasModelLoaded(model) do Wait(0) end
print(GetVehicleModelNumberOfSeats(model))
SetModelAsNoLongerNeeded(model)
```

See also: RequestModel, HasModelLoaded, IsModelAVehicle
