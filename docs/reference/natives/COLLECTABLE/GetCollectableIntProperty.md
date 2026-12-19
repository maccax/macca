---
name: GetCollectableIntProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableIntProperty

Looks up a collectable property by two codes, writes its value and reports lookup success separately.

```lua
GetCollectableIntProperty(itemCode: integer, property: integer): (boolean, integer)
```

## Parameters

- `itemCode` (integer): Collectable key.
- `property` (integer): Property key.

## Returns

- `result` (boolean): result
- `result` (integer): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetCollectableIntProperty(0, 0)
print(result, result)
```
