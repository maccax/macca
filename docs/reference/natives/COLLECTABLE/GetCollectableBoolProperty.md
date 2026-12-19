---
name: GetCollectableBoolProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableBoolProperty

Writes a one-byte collectable property selected by two codes. The boolean is separate from the output byte.

```lua
GetCollectableBoolProperty(itemKey: Hash, property: Hash): (boolean, boolean)
```

## Parameters

- `itemKey` (Hash): Collectable item key.
- `property` (Hash): Property key to look up.

## Returns

- `result` (boolean): result
- `result` (boolean): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetCollectableBoolProperty(itemKey, property)
print(result, result)
```
