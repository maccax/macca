---
name: SetEntityMaxHealth
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityMaxHealth

Sets the maximum health of a supported entity.

```lua
SetEntityMaxHealth(entity: Entity, maxHealth: integer): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `maxHealth` (integer): Maximum health in hit points. Negative values are ignored.

## Returns

No return value.

## Notes

Client only.
