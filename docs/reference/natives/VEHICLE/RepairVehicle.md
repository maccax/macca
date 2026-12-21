---
name: RepairVehicle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# RepairVehicle

Requests a vehicle repair.

```lua
RepairVehicle(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the broken windows came back.

## Example

```lua
RepairVehicle(GetVehiclePedIsUsing(PlayerPedId()))
```
