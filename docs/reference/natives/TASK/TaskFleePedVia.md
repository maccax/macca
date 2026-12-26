---
name: TaskFleePedVia
kind: native
category: TASK
status: stable
confidence: probable
---

# TaskFleePedVia

Directs the ped to flee another ped via an intermediate point.

```lua
TaskFleePedVia(ped: Ped, targetPed: Ped, viaPosition: vector3, fleeMode: integer, fleeFlags: int64): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `viaPosition` (vector3): Intermediate world position on the escape route.
- `fleeMode` (integer): Selector for the flee behaviour. Mode meanings are not confirmed yet.
- `fleeFlags` (int64): 64-bit mask defining options for the flee task. Zero leaves all these bits clear.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' runs away from the player, through this place
local function fleeMeVia(ped, place)
    TaskFleePedVia(ped, PlayerPedId(), place, 0, 0)
end
```
