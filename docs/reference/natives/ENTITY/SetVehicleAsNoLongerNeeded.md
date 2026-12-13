---
name: SetVehicleAsNoLongerNeeded
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# SetVehicleAsNoLongerNeeded

Releases the script's claim on a vehicle and can clear the supplied reference.

```lua
SetVehicleAsNoLongerNeeded(vehicleRef: inout<Vehicle>): void
```

## Parameters

- `vehicleRef` (inout<Vehicle>): Writable storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- SetVehicleAsNoLongerNeeded requires writable native storage.
```

See also: IsEntityAMissionEntity, SetPedAsNoLongerNeeded, DoesThreadOwnThisEntity
