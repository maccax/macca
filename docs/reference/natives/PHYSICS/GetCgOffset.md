---
name: GetCgOffset
kind: native
category: PHYSICS
status: experimental
confidence: strong
---

# GetCgOffset

Returns the centre-of-gravity offset from the entity’s physics data.

```lua
GetCgOffset(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The centre-of-gravity offset from the entity’s physics data.

## Notes

Client only.
