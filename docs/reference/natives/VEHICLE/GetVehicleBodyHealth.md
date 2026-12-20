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

Client only. Seen in game on 20/12/2026: from 0 to 1, 1 for a new vehicle.

## Example

```lua
print(GetVehicleBodyHealth(GetVehiclePedIsUsing(PlayerPedId())))
```
