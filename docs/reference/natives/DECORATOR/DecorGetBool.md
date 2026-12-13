---
name: DecorGetBool
kind: native
category: DECORATOR
status: experimental
confidence: strong
---

# DecorGetBool

Tests whether the boolean stored on the entity is true.

```lua
DecorGetBool(entity: Entity, key: Hash): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.

## Returns

True if the boolean stored on the entity is true.

## Notes

Client only. An absent or unreadable boolean yields false. Check DecorExistOn when absence matters.

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
