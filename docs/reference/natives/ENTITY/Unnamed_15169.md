---
name: Unnamed_15169
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# Unnamed_15169

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a move to world coordinates with two switches and two scalar values. The first scalar is checked before the move. Its unit is not known yet.

```lua
Unnamed_15169(entity: Entity, position: vector3, firstValue: number, optionA: boolean, optionB: boolean, placementValue: number): void
```

## Parameters

- `entity` (Entity): World entity reference.
- `position` (vector3): Destination in world coordinates (x, y, z).
- `firstValue` (number): First numeric input. Its unit is not known yet.
- `optionA` (boolean): First switch. What it changes in the game is not known yet. Seen in the game: 0, 1.
- `optionB` (boolean): Second switch. What it changes in the game is not known yet. Seen in the game: 1, 0.
- `placementValue` (number): Single-precision placement argument. Its unit and valid range are not known yet. Seen in the game: -1f.

## Returns

No return value.

## Notes

Experimental client call.

See also: SetEntityCoordsNoOffset, QueueEntityCoordsNoOffset

Nobody knows its real name yet: `Unnamed_15169` is a placeholder. An idea? Open an issue.
