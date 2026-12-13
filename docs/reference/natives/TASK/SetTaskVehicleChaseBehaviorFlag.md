---
name: SetTaskVehicleChaseBehaviorFlag
kind: native
category: TASK
status: experimental
confidence: probable
---

# SetTaskVehicleChaseBehaviorFlag

Changes a behaviour flag on the driver's pursuit task.

```lua
SetTaskVehicleChaseBehaviorFlag(ped: Ped, flagIndex: integer, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `flagIndex` (integer): Index of the individual behaviour flag to read or change.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
