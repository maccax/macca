---
name: DoesEntityBelongToThisScript
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# DoesEntityBelongToThisScript

Tests whether the entity belongs to the calling script.

```lua
DoesEntityBelongToThisScript(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity belongs to the calling script.

## Notes

Client only.

See also: IsEntityAMissionEntity
