---
name: SetVehicleDoorsShut
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleDoorsShut

Closes all doors on the vehicle.

```lua
SetVehicleDoorsShut(vehicle: Vehicle, instantly: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `instantly` (boolean): true requests an immediate change, false allows the normal transition.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleDoorsShut(vehicle, false) end
```

See also: GetVehicleDoorLockStatus, SetVehicleDoorShut
