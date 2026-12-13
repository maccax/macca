---
name: SetDoorAllowedToBeBrokenOff
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetDoorAllowedToBeBrokenOff

Controls whether a particular door can break away.

```lua
SetDoorAllowedToBeBrokenOff(vehicle: Vehicle, doorIndex: integer, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
