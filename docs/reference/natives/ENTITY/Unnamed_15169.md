---
name: Unnamed_15169
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# Unnamed_15169

Queues a move to world coordinates with two switches and two scalar values. The first scalar is checked before the move. Its unit is unresolved.

```lua
Unnamed_15169(entity: Entity, position: vector3, firstValue: number, optionA: boolean, optionB: boolean, placementValue: number): void
```

## Parameters

- `entity` (Entity): World entity reference.
- `position` (vector3): Destination in world coordinates (x, y, z).
- `firstValue` (number): First numeric input. Its unit is unresolved.
- `optionA` (boolean): First switch. Its gameplay effect is unresolved. Observed literals include 0, 1.
- `optionB` (boolean): Second switch. Its gameplay effect is unresolved. Observed literals include 1, 0.
- `placementValue` (number): Single-precision placement argument. Its unit and valid range are unresolved. Observed literals include -1f.

## Returns

No return value.

## Notes

Experimental client call.

See also: SetEntityCoordsNoOffset, QueueEntityCoordsNoOffset

Nobody knows its real name yet: `Unnamed_15169` is a placeholder. An idea? Open an issue.
