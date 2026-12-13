---
name: DecorIsRegisteredAsType
kind: native
category: DECORATOR
status: experimental
confidence: verified
---

# DecorIsRegisteredAsType

Tests whether the decorator key is registered with the requested type.

```lua
DecorIsRegisteredAsType(key: Hash, decorType: integer): boolean
```

## Parameters

- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `decorType` (integer): Decorator type code. 2 is boolean, 3 a signed 32-bit integer, 4 an encoded 32-bit string value, and 7 a 64-bit value used for flags. Observed values (3, 2).

## Returns

True if the decorator key is registered with the requested type.

## Notes

Client only. 2 selects booleans and 3 selects integers.

See also: DecorExistOn, DecorGetInt, DecorGetBool
