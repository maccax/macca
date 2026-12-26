---
name: GetCollectablePropertyAtIndex
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectablePropertyAtIndex

Reads a 32-bit value from an indexed item property. The return value indicates that the property was found.

```lua
GetCollectablePropertyAtIndex(collectableHash: Hash, property: Hash, propertyIndex: integer): (boolean, uint32)
```

## Parameters

- `collectableHash` (Hash): Collectable item hash.
- `property` (Hash): Key of a property defined on the target record.
- `propertyIndex` (integer): Index within the property. Use only an index known to exist.

## Returns

- `result` (boolean): Reads a 32-bit value from an indexed item property. The return value indicates that the property was found.
- `propertyOut` (uint32): Receives the 32-bit word read from the property.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, propertyOut = GetCollectablePropertyAtIndex(collectableHash, property, 0)
print(result, propertyOut)
```
