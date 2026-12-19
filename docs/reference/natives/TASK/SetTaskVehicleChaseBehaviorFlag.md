---
name: SetTaskVehicleChaseBehaviorFlag
kind: native
category: TASK
status: stable
confidence: strong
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTaskVehicleChaseBehaviorFlag(PlayerPedId(), 0, true)
```
