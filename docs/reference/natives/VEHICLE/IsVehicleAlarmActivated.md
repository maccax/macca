---
name: IsVehicleAlarmActivated
kind: native
category: VEHICLE
status: experimental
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

Checks whether the vehicle alarm is currently active.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsVehicleAlarmActivated(GetVehiclePedIsUsing(PlayerPedId())))
```
