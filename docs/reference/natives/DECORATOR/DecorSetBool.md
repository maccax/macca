---
name: DecorSetBool
kind: native
category: DECORATOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 3: a whole number; 2: true or false. Only this player sees it: for everyone, Entity(ped).state.
local key = 'my_flag'
DecorRegister(key, 2)
DecorSetBool(PlayerPedId(), key, true)
print(DecorGetBool(PlayerPedId(), key))
```

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
