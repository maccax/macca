---
name: SetVehicleAutomaticallyAttaches
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleAutomaticallyAttaches

Changes automatic vehicle attachment behaviour.

```lua
SetVehicleAutomaticallyAttaches(vehicle: Vehicle, enabled: boolean, attachOption: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.
- `attachOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
