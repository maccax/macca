---
name: DecorExistOn
kind: native
category: DECORATOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DecorExistOn(PlayerPedId(), key))
```

See also: DecorIsRegisteredAsType, DecorGetInt, DecorGetBool
