---
name: GetCollectableCategoryPropertyAtIndex
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryPropertyAtIndex

Reads an indexed property of a collectable record.

```lua
GetCollectableCategoryPropertyAtIndex(key: integer, group: integer, selector: integer, index: integer): (boolean, uint32)
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.
- `group` (integer): 32-bit integer. Which values are valid is not known yet.
- `selector` (integer): Selects a variant or field for this operation.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence.

## Returns

- `found` (boolean): True when the game found it.
- `value` (uint32): The property.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = GetCollectableCategoryPropertyAtIndex(0, 0, 0, 0)
print(found, value)
```
