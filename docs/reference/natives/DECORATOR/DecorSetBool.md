---
name: DecorSetBool
kind: native
category: DECORATOR
status: experimental
confidence: strong
---

# DecorSetBool

Stores a boolean on the entity under the registered key.

```lua
DecorSetBool(entity: Entity, key: Hash, boolValue: boolean): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `boolValue` (boolean): Boolean value to store, true or false. Observed values (1, 0).

## Returns

True if the entity resolves for writing. Read the key back to confirm storage.

## Notes

Client only.

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
