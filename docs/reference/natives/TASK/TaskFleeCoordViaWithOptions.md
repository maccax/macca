---
name: TaskFleeCoordViaWithOptions
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskFleeCoordViaWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Makes the character flee a point via an intermediate position with distance and duration options.

```lua
TaskFleeCoordViaWithOptions(ped: Ped, threatPosition: vector3, fleeMode: integer, viaPosition: vector3, fleeFlags: int64, fleeDistance: number, duration: integer, extraTarget: bytes[16]): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `threatPosition` (vector3): World position to flee from.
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
TaskFleeCoordViaWithOptions(ped, threatPosition, fleeMode, viaPosition, fleeFlags, fleeDistance, duration, extraTarget)
```
