---
name: IsVehicleAttachedToTrailer
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleAttachedToTrailer

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
