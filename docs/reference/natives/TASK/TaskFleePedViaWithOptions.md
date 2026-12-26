---
name: TaskFleePedViaWithOptions
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskFleePedViaWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Makes the character flee another character via the given point with distance and duration options.

```lua
TaskFleePedViaWithOptions(ped: Ped, targetPed: Ped, fleeMode: integer, viaPosition: vector3, fleeFlags: int64, fleeDistance: number, duration: integer, extraTarget: bytes[16]): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `targetPed` (Ped): A different live target ped.
- `fleeMode` (integer): Flee mode to use.
- `viaPosition` (vector3): Requested intermediate point during the escape.
- `fleeFlags` (int64): Flee flags. This variant forces the intermediate route option.
- `fleeDistance` (number): Requested escape distance.
- `duration` (integer): Positive duration or -1 for special handling. Unit not confirmed yet.
- `extraTarget` (bytes[16]): Extra sixteen-byte target data. Use a zeroed block for the initial test.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TaskFleePedViaWithOptions(ped, targetPed, fleeMode, viaPosition, fleeFlags, fleeDistance, duration, extraTarget)
```
