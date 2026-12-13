---
name: DecorGetInt
kind: native
category: DECORATOR
status: experimental
confidence: strong
---

# DecorGetInt

Returns the signed integer stored under the key.

```lua
DecorGetInt(entity: Entity, key: Hash): integer
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.

## Returns

The signed integer stored under the key.

## Notes

Client only. An absent or unreadable integer yields 0. Use DecorExistOn to distinguish absence from a stored zero.

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetBool
