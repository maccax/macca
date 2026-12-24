---
name: DecorRegister
kind: native
category: DECORATOR
status: stable
confidence: strong
---

# DecorRegister

Registers a decorator key and its value type while registration is open.

```lua
DecorRegister(key: Hash, decorType: integer): void
```

## Parameters

- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `decorType` (integer): Decorator type code. 2 is boolean, 3 a signed 32-bit integer, 4 an encoded 32-bit string value, and 7 a 64-bit value used for flags. Observed values (2, 3, 4, 7).

## Returns

No return value.

## Notes

Client only. Registration can be closed. Check DecorIsRegisteredAsType after registering. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 3: a whole number; 2: true or false. Only this player sees it: for everyone, Entity(ped).state.
local key = 'my_counter'
DecorRegister(key, 3)
print(DecorIsRegisteredAsType(key, 3))
```

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
