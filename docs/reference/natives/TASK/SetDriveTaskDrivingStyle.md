---
name: SetDriveTaskDrivingStyle
kind: native
category: TASK
status: experimental
confidence: strong
---

# SetDriveTaskDrivingStyle

Changes how the ped drives during its current driving task.

```lua
SetDriveTaskDrivingStyle(ped: Ped, drivingStyle: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood. Observed values include 1, 1064983, 8519680.

## Returns

No return value.

## Notes

Client only.
