---
name: DecorSetInt
kind: native
category: DECORATOR
status: experimental
confidence: strong
---

# DecorSetInt

Stores a signed integer on this entity under the registered key.

```lua
DecorSetInt(entity: Entity, key: Hash, intValue: integer): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `intValue` (integer): Signed 32-bit value to store. Observed values (0, 1, 159516293).

## Returns

True if the entity resolves for writing. Read the key back to confirm storage.

## Notes

Client only.

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
