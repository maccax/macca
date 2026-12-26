---
name: GetCollectablePropertyAtIndex
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# GetCollectablePropertyAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
GetCollectablePropertyAtIndex(collectableHash, property, propertyIndex)
```
