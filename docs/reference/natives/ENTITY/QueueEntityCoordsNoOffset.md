---
name: QueueEntityCoordsNoOffset
kind: native
category: ENTITY
status: stable
confidence: strong
---

# QueueEntityCoordsNoOffset

Queues a move to world coordinates. When the queue drains, it applies the same position update as SetEntityCoordsNoOffset. The meanings of the three switches and the final scalar are unresolved.

```lua
QueueEntityCoordsNoOffset(entity: Entity, position: vector3, optionA: boolean, optionB: boolean, optionC: boolean, placementValue: number): void
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `position` (vector3): Destination in world coordinates (x, y, z).
- `optionA` (boolean): First switch. Its gameplay effect is unresolved.
- `optionB` (boolean): Second switch. Its gameplay effect is unresolved.
- `optionC` (boolean): Third switch. Its gameplay effect is unresolved.
- `placementValue` (number): Single-precision placement argument. Its unit and valid range are unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueueEntityCoordsNoOffset(PlayerPedId(), GetEntityCoords(PlayerPedId()), true, true, true, 1.0)
```

See also: SetEntityCoordsNoOffset, Unnamed_15169
