---
name: GetCollectableNumericProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableNumericProperty

Reads a 32-bit numeric item property. Signedness is not confirmed yet.

```lua
GetCollectableNumericProperty(collectable: Hash, property: Hash): (boolean, uint32)
```

## Parameters

- `collectable` (Hash): Collectable item key.
- `property` (Hash): Key of the property to read.

## Returns

- `result` (boolean): Reads a 32-bit numeric item property. Signedness is not confirmed yet.
- `wordOut` (uint32): Receives the raw 32-bit value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, wordOut = GetCollectableNumericProperty(collectable, property)
print(result, wordOut)
```
