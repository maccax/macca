---
name: DecorGetBool
kind: native
category: DECORATOR
status: stable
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

Client only. An absent or unreadable boolean yields false. Check DecorExistOn when absence matters. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 3: a whole number; 2: true or false. Only this player sees it: for everyone, Entity(ped).state.
local key = 'my_flag'
DecorRegister(key, 2)
DecorSetBool(PlayerPedId(), key, true)
print(DecorGetBool(PlayerPedId(), key))
```

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
