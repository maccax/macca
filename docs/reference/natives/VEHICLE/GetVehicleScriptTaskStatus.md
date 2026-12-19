---
name: GetVehicleScriptTaskStatus
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleScriptTaskStatus

Reads the status of a vehicle task. Returns seven if the task or vehicle cannot be found.

```lua
GetVehicleScriptTaskStatus(vehicle: Vehicle, taskId: integer): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `taskId` (integer): Vehicle task code to monitor.

## Returns

Unsigned 32-bit result.

## Notes

Client only. The current result markers cannot retrieve this unsigned result. The example discards it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleScriptTaskStatus(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
