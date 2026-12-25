---
name: IsVehicleAttachedToTrailer
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleAttachedToTrailer

Checks whether the vehicle has a trailer attached.

```lua
IsVehicleAttachedToTrailer(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether the vehicle has a trailer attached.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsVehicleAttachedToTrailer(GetVehiclePedIsUsing(PlayerPedId())))
```
