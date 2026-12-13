---
name: DecorExistOn
kind: native
category: DECORATOR
status: experimental
confidence: strong
---

# DecorExistOn

Tests whether the entity has a value for the decorator key.

```lua
DecorExistOn(entity: Entity, key: Hash): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.

## Returns

True if the entity has a value for the decorator key.

## Notes

Client only.

See also: DecorIsRegisteredAsType, DecorGetInt, DecorGetBool
