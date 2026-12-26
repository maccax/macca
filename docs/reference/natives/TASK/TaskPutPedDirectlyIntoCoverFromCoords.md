---
name: TaskPutPedDirectlyIntoCoverFromCoords
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskPutPedDirectlyIntoCoverFromCoords

Requests cover. Supply at most one source ped or vehicle. With both references set to zero, pass a world position for the source. The cover position comes next.

```lua
TaskPutPedDirectlyIntoCoverFromCoords(ped: Ped, sourcePed: Ped, sourceVehicle: Vehicle, sourcePosition: vector3, coverPosition: vector3, timeoutMs: integer, modeSwitch: boolean, coverId: integer, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `sourcePed` (Ped): The ped they take cover from, or 0.
- `sourceVehicle` (Vehicle): The vehicle they take cover from, or 0.
- `sourcePosition` (vector3): The position they take cover from, without a ped or a vehicle.
- `coverPosition` (vector3): World position at which cover is sought.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `coverId` (integer): The identifier of a cover point; 0: none.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskPutPedDirectlyIntoCoverFromCoords(ped, sourcePed, sourceVehicle, sourcePosition, coverPosition, timeoutMs, modeSwitch, coverId, optionA)
```
