---
name: RemoveVehicleStuckCheck
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RemoveVehicleStuckCheck

Removes the vehicle's stuck check.

```lua
RemoveVehicleStuckCheck(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveVehicleStuckCheck(GetVehiclePedIsUsing(PlayerPedId()))
```
