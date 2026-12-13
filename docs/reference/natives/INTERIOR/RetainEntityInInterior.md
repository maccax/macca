---
name: RetainEntityInInterior
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# RetainEntityInInterior

Associates the entity with the specified interior for retention.

```lua
RetainEntityInInterior(entity: Entity, interior: integer): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.
- `interior` (integer): Identifier returned by an interior lookup.

## Returns

No direct return value.

## Notes

Client only.
