---
name: GetIsAnimal
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetIsAnimal

Tests whether the entity represents an animal.

```lua
GetIsAnimal(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity represents an animal.

## Notes

Client only.

See also: GetIsBird, GetEntityCarryingFlag, IsEntityOnTrainTrack
