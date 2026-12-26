---
name: TaskEvasiveAnimFromCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskEvasiveAnimFromCoord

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskEvasiveAnimFromCoord(PlayerPedId(), GetEntityCoords(PlayerPedId()), 0)
```
