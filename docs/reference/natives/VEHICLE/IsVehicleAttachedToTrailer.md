---
name: IsVehicleAttachedToTrailer
kind: native
category: VEHICLE
status: stable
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

True if the vehicle has a trailer attached.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleAttachedToTrailer(GetVehiclePedIsUsing(PlayerPedId())))
```
