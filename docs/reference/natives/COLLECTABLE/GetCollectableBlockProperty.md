---
name: GetCollectableBlockProperty
kind: native
category: COLLECTABLE
status: stable
confidence: verified
---

# GetCollectableBlockProperty

Reads a sixteen-byte property of a collectable item.

```lua
GetCollectableBlockProperty(itemKey: Hash, propertyKey: Hash): (boolean, bytes[16])
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `propertyKey` (Hash): Property key to look up.

## Returns

- `found` (boolean): True when the game found it.
- `value` (bytes[16]): The property.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = GetCollectableBlockProperty(itemKey, propertyKey)
print(found, value)
```
