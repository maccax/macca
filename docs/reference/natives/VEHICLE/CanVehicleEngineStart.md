---
name: CanVehicleEngineStart
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# CanVehicleEngineStart

Checks whether the vehicle appears able to start.

```lua
CanVehicleEngineStart(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

True if the vehicle's engine appears able to start.

## Notes

Client only. Checked in game on 21/12/2026: true for an ordinary car.

## Example

```lua
print(CanVehicleEngineStart(GetVehiclePedIsUsing(PlayerPedId())))
```
