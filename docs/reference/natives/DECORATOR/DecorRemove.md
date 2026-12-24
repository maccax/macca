---
name: DecorRemove
kind: native
category: DECORATOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 3: a whole number; 2: true or false. Only this player sees it: for everyone, Entity(ped).state.
local key = 'my_counter'
DecorRegister(key, 3)
DecorSetInt(PlayerPedId(), key, 12)
DecorRemove(PlayerPedId(), key)
print(DecorExistOn(PlayerPedId(), key))
```

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
