---
name: DecorRemove
kind: native
category: DECORATOR
status: experimental
confidence: strong
---

# DecorRemove

Removes the decorator value from this entity.

```lua
DecorRemove(entity: Entity, key: Hash): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.

## Returns

True if removal reports success.

## Notes

Client only.

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
