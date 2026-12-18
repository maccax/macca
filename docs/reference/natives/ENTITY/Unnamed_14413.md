---
name: Unnamed_14413
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# Unnamed_14413

Queues a move to world coordinates. When the queue drains, it applies the same position update as SetEntityCoordsNoOffset. The meanings of the three switches and the final scalar are unresolved.

```lua
Unnamed_14413(entity: Entity, position: vector3, optionA: boolean, optionB: boolean, optionC: boolean, placementValue: number): void
```

## Parameters

- `entity` (Entity): World entity reference.
- `position` (vector3): Destination in world coordinates (x, y, z).
- `optionA` (boolean): First switch. Its gameplay effect is unresolved.
- `optionB` (boolean): Second switch. Its gameplay effect is unresolved.
- `optionC` (boolean): Third switch. Its gameplay effect is unresolved.
- `placementValue` (number): Single-precision placement argument. Its unit and valid range are unresolved.

## Returns

No return value.

## Notes

Experimental client call.

See also: SetEntityCoordsNoOffset, Unnamed_15169

Nobody knows its real name yet: `Unnamed_14413` is a placeholder. An idea? Open an issue.
