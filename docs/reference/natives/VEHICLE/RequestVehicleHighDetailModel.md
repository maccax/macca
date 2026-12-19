---
name: RequestVehicleHighDetailModel
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RequestVehicleHighDetailModel

Requests the high-detail model for the vehicle.

```lua
RequestVehicleHighDetailModel(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestVehicleHighDetailModel(GetVehiclePedIsUsing(PlayerPedId()))
```
