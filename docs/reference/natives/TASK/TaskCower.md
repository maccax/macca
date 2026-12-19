---
name: TaskCower
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskCower

Tells the ped to cower.

```lua
TaskCower(ped: Ped, durationMs: integer, targetEntity: Entity, mode: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskCower(PlayerPedId(), 0, PlayerPedId(), 0)
```
