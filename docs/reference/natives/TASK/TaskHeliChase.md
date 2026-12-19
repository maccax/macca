---
name: TaskHeliChase
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskHeliChase

Assigns a helicopter pursuit relative to a target.

```lua
TaskHeliChase(ped: Ped, targetEntity: Entity, offset: vector3): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `offset` (vector3): Offset relative to the reference entity along its axes.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskHeliChase(PlayerPedId(), PlayerPedId(), GetEntityCoords(PlayerPedId()))
```
