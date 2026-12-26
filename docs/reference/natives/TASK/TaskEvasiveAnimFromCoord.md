---
name: TaskEvasiveAnimFromCoord
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskEvasiveAnimFromCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a dodge animation relative to a world point.

```lua
TaskEvasiveAnimFromCoord(ped: Ped, evasionPoint: vector3, mode: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `evasionPoint` (vector3): Reference point for the dodge.
- `mode` (integer): Task mode. Use a known valid value.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TaskEvasiveAnimFromCoord(ped, evasionPoint, mode)
```
