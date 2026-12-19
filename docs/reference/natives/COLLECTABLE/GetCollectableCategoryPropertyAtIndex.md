---
name: GetCollectableCategoryPropertyAtIndex
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableCategoryPropertyAtIndex

Reads an indexed property of a collectible record into the supplied output.

```lua
GetCollectableCategoryPropertyAtIndex(key: integer, group: integer, selector: integer, index: integer): (boolean, uint32)
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are unresolved.
- `group` (integer): 32-bit integer. The valid domain is unresolved.
- `selector` (integer): Selects a variant or field for this operation.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence.

## Returns

- `result` (boolean): result
- `output` (uint32): output

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, output = GetCollectableCategoryPropertyAtIndex(0, 0, 0, 0)
print(result, output)
```
