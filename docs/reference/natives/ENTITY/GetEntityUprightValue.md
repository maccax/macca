---
name: GetEntityUprightValue
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetEntityUprightValue

Returns the world Z component of the entity's up axis, approximately -1 inverted and +1 upright.

```lua
GetEntityUprightValue(entity: Entity): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The world Z component of the entity's up axis, approximately -1 inverted and +1 upright.

## Notes

Client only. A level entity normally gives +1. An unresolved entity gives 0.
