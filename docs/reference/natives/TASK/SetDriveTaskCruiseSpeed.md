---
name: SetDriveTaskCruiseSpeed
kind: native
category: TASK
status: experimental
confidence: strong
---

# SetDriveTaskCruiseSpeed

Changes the cruise speed for the driver's current task.

```lua
SetDriveTaskCruiseSpeed(ped: Ped, speed: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command. Observed values include 100.

## Returns

No return value.

## Notes

Client only.
