---
name: GetCollectableNumericProperty
kind: native
category: COLLECTABLE
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- collectable: collectable item key
-- property: key of the property to read
print(GetCollectableNumericProperty(collectable, property))
```
