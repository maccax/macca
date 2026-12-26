---
name: DecorIsRegisteredAsType
kind: native
category: DECORATOR
status: stable
confidence: verified
---

# DecorIsRegisteredAsType

Tests whether the decorator key is registered with the requested type.

```lua
DecorIsRegisteredAsType(key: Hash, decorType: integer): boolean
```

## Parameters

- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `decorType` (integer): Decorator type code. 2 is boolean, 3 a signed 32-bit integer, 4 an encoded 32-bit string value, and 7 a 64-bit value used for flags. Seen in the game: 3, 2.

## Returns

True if the decorator key is registered with the requested type.

## Notes

Client only. 2 selects booleans and 3 selects integers. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 3: a whole number; 2: true or false. Only this player sees it: for everyone, Entity(ped).state.
local key = 'my_counter'
DecorRegister(key, 3)
print(DecorIsRegisteredAsType(key, 3))
```

See also: DecorExistOn, DecorGetInt, DecorGetBool
