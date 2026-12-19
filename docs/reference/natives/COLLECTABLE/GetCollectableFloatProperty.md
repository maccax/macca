---
name: GetCollectableFloatProperty
kind: native
category: COLLECTABLE
status: stable
confidence: verified
---

# GetCollectableFloatProperty

Writes a floating-point collectable property only when the two-code lookup succeeds.

```lua
GetCollectableFloatProperty(itemKey: Hash, property: Hash): (boolean, number)
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `property` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (number): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetCollectableFloatProperty(itemKey, property)
print(result, result)
```
