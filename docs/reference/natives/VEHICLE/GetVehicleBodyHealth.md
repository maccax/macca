---
name: GetVehicleBodyHealth
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleBodyHealth

Returns the vehicle's body health on the body damage scale.

```lua
GetVehicleBodyHealth(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The vehicle's body health on the body damage scale.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleBodyHealth(GetVehiclePedIsUsing(PlayerPedId())))
```
