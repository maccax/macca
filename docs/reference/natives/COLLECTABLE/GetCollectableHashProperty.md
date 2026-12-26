---
name: GetCollectableHashProperty
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# GetCollectableHashProperty

Looks up a key in a collectable item's properties.

```lua
GetCollectableHashProperty(collectable: Hash, property: Hash): (boolean, Hash)
```

## Parameters

- `collectable` (Hash): Collectable item key.
- `property` (Hash): Key of the property to read.

## Returns

- `result` (boolean): Looks up a key in a collectable item's properties.
- `hashOut` (Hash): Receives the key on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, hashOut = GetCollectableHashProperty(collectable, property)
print(result, hashOut)
```
