---
name: IsVehicleAlarmActivated
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsVehicleAlarmActivated

Checks whether the vehicle alarm is currently active.

```lua
IsVehicleAlarmActivated(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

True if the vehicle's alarm is active.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleAlarmActivated(GetVehiclePedIsUsing(PlayerPedId())))
```
