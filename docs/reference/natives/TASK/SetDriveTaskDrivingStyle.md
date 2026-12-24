---
name: SetDriveTaskDrivingStyle
kind: native
category: TASK
status: stable
confidence: strong
---

# SetDriveTaskDrivingStyle

Changes how the ped drives during its current driving task.

```lua
SetDriveTaskDrivingStyle(ped: Ped, drivingStyle: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `drivingStyle` (uint32): How to drive: add the numbers of [numbers.md](../../numbers.md) together, for example 1 (stops for cars) + 128 (stops at the lights).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- this driver now stops for cars (1) and at the lights (128)
local function careful(driver)
    SetDriveTaskDrivingStyle(driver, 1 + 128)
end
```
