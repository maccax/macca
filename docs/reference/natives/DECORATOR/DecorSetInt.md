---
name: DecorSetInt
kind: native
category: DECORATOR
status: stable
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
- `intValue` (integer): Signed 32-bit value to store. Seen in the game: 0, 1, 159516293.

## Returns

True if the entity resolves for writing. Read the key back to confirm storage.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 3: a whole number; 2: true or false. Only this player sees it: for everyone, Entity(ped).state.
local key = 'my_counter'
DecorRegister(key, 3)
DecorSetInt(PlayerPedId(), key, 12)
print(DecorGetInt(PlayerPedId(), key))
```

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
