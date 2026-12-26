---
name: TryGetEntityFromIdentifierKey
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# TryGetEntityFromIdentifierKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up an entity by its 64-bit key and writes the entity reference only on success.

```lua
TryGetEntityFromIdentifierKey(identifier: bytes[8]): (boolean, Entity)
```

## Parameters

- `identifier` (bytes[8]): Eight-byte lookup key.

## Returns

- `result` (boolean): Looks up an entity by its 64-bit key and writes the entity reference only on success.
- `entityOut` (Entity): Reference to the matching entity.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- identifier: eight-byte lookup key
print(TryGetEntityFromIdentifierKey(identifier))
```
