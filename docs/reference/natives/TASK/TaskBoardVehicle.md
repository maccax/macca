---
name: TaskBoardVehicle
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskBoardVehicle

Requests boarding. Zero uses the default selection. A nonzero value must match an entry identifier on the vehicle.

```lua
TaskBoardVehicle(ped: Ped, vehicle: Vehicle, timeoutMs: integer, entryId: integer, moveBlendRatio: number, enterFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `entryId` (integer): The identifier of one of the entries of the vehicle; 0: the default one.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `enterFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskBoardVehicle(ped, vehicle, timeoutMs, entryId, moveBlendRatio, enterFlags)
```
