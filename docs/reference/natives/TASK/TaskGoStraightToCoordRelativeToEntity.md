---
name: TaskGoStraightToCoordRelativeToEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGoStraightToCoordRelativeToEntity

Moves the ped to a position relative to an entity.

```lua
TaskGoStraightToCoordRelativeToEntity(ped: Ped, targetEntity: Entity, offset: vector3, speed: number, timeoutMs: integer, mode: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `offset` (vector3): Offset relative to the reference entity along its axes.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskGoStraightToCoordRelativeToEntity(PlayerPedId(), PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, 0, 0)
```
