---
name: AddVehicleStuckCheck
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# AddVehicleStuckCheck

Registers the vehicle for stuck checks if a slot is free.

```lua
AddVehicleStuckCheck(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddVehicleStuckCheck(GetVehiclePedIsUsing(PlayerPedId()))
```
