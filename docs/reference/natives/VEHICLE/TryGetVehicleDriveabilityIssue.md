---
name: TryGetVehicleDriveabilityIssue
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# TryGetVehicleDriveabilityIssue

Checks for a condition affecting drivability and writes its code.

```lua
TryGetVehicleDriveabilityIssue(vehicle: Vehicle): (boolean, integer)
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

- `result` (boolean): Checks for a condition affecting drivability and writes its code.
- `stateOut` (integer): Detected state code or zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(TryGetVehicleDriveabilityIssue(GetVehiclePedIsUsing(PlayerPedId())))
```
