---
name: GetEntityAttachedTo
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityAttachedTo

Returns the attachment parent, or 0 if there is no resolved parent.

```lua
GetEntityAttachedTo(child: Entity): Entity
```

## Parameters

- `child` (Entity): Handle of the entity mounted on the parent.

## Returns

The attachment parent, or 0 if there is no resolved parent.

## Notes

Client only.

See also: IsEntityAttached
