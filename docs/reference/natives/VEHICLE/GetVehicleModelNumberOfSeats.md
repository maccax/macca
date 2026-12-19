---
name: GetVehicleModelNumberOfSeats
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleModelNumberOfSeats

Returns the number of seats defined by a vehicle model.

```lua
GetVehicleModelNumberOfSeats(modelId: Model): integer
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

The number of seats defined by a vehicle model.

## Notes

Client only. An unresolved model or a model outside the vehicle class gives 0. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleModelNumberOfSeats(0))
```
