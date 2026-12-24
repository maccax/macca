---
name: GetCollectableFloatProperty
kind: native
category: COLLECTABLE
status: stable
confidence: verified
---

# GetCollectableFloatProperty

Reads a number of a collectable item.

```lua
GetCollectableFloatProperty(itemKey: Hash, property: Hash): (boolean, number)
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `property` (Hash): Property key to look up.

## Returns

- `found` (boolean): True when the game found it.
- `value` (number): The property.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = GetCollectableFloatProperty(itemKey, property)
print(found, value)
```
