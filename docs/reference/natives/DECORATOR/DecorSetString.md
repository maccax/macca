---
name: DecorSetString
kind: native
category: DECORATOR
status: stable
confidence: verified
---

# DecorSetString

Stores an encoded string identifier under a decorator key.

```lua
DecorSetString(entity: Entity, key: Hash, stringId: integer): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `stringId` (integer): Encoded 32-bit string value. The encoding required for arbitrary text is not confirmed yet.

## Returns

True if the entity resolves for writing. Check the key separately to confirm storage.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DecorSetString(PlayerPedId(), key, 0))
```

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
