---
name: DecorSetString
kind: native
category: DECORATOR
status: experimental
confidence: probable
---

# DecorSetString

Stores an encoded string identifier under a decorator key.

```lua
DecorSetString(entity: Entity, key: Hash, stringId: integer): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `stringId` (integer): Encoded 32-bit string value. The encoding required for arbitrary text remains unconfirmed.

## Returns

True if the entity resolves for writing. Check the key separately to confirm storage.

## Notes

Experimental client call.

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
