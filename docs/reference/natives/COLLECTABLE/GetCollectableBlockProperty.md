---
name: GetCollectableBlockProperty
kind: native
category: COLLECTABLE
status: stable
confidence: verified
---

# GetCollectableBlockProperty

Copies a sixteen-byte collectable item property if present.

```lua
GetCollectableBlockProperty(itemKey: Hash, propertyKey: Hash): (boolean, bytes[16])
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `propertyKey` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (bytes[16]): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetCollectableBlockProperty(itemKey, propertyKey)
print(result, result)
```
