---
name: DecorGetInt
kind: native
category: DECORATOR
status: stable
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

Client only. An absent or unreadable integer yields 0. Use DecorExistOn to distinguish absence from a stored zero. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 3: a whole number; 2: true or false. Only this player sees it: for everyone, Entity(ped).state.
local key = 'my_counter'
DecorRegister(key, 3)
DecorSetInt(PlayerPedId(), key, 12)
print(DecorGetInt(PlayerPedId(), key))
```

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetBool
