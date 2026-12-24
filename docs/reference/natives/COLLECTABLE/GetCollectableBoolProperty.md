---
name: GetCollectableBoolProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableBoolProperty

Reads a true or false property of a collectable item.

```lua
GetCollectableBoolProperty(itemKey: Hash, property: Hash): (boolean, boolean)
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `property` (Hash): Property key to look up.

## Returns

- `found` (boolean): True when the game found it.
- `value` (boolean): The property.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = GetCollectableBoolProperty(itemKey, property)
print(found, value)
```
