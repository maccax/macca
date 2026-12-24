---
name: GetCollectableIntProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableIntProperty

Reads a whole number of a collectable item.

```lua
GetCollectableIntProperty(itemCode: integer, property: integer): (boolean, integer)
```

## Parameters

- `itemCode` (integer): Collectable key.
- `property` (integer): Property key.

## Returns

- `found` (boolean): True when the game found it.
- `value` (integer): The property.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = GetCollectableIntProperty(0, 0)
print(found, value)
```
