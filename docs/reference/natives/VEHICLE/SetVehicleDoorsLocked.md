---
name: SetVehicleDoorsLocked
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorsLocked

Changes the lock state of the vehicle’s doors.

```lua
SetVehicleDoorsLocked(vehicle: Vehicle, lockStatus: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `lockStatus` (integer): Door lock code. Use 1 to unlock or 2 to lock. Other states are unconfirmed.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleDoorsLocked(vehicle, 1) end
```

See also: GetVehicleDoorAngleRatio, GetVehicleDoorLockStatus
