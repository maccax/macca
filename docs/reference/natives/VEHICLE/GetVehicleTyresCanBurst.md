---
name: GetVehicleTyresCanBurst
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleTyresCanBurst

Checks whether the vehicle's tyres can burst.

```lua
GetVehicleTyresCanBurst(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether the vehicle's tyres can burst.

## Notes

Client only. Checked in game on 21/12/2026: true for an ordinary car.

## Example

```lua
print(GetVehicleTyresCanBurst(GetVehiclePedIsUsing(PlayerPedId())))
```
