---
name: IsEntityAttachedToAnyPed
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityAttachedToAnyPed

Tests whether the attachment parent is a ped.

```lua
IsEntityAttachedToAnyPed(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the attachment parent is a ped.

## Notes

Client only.
