---
name: GetCollectableHashProperty
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# GetCollectableHashProperty

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- collectable: collectable item key
-- property: key of the property to read
print(GetCollectableHashProperty(collectable, property))
```
