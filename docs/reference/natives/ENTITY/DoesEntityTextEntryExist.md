---
name: DoesEntityTextEntryExist
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# DoesEntityTextEntryExist

Checks whether a text entry exists at this index on the entity.

```lua
DoesEntityTextEntryExist(entity: Entity, index: uint32): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `index` (uint32): Zero-based index to test.

## Returns

Checks whether a text entry exists at this index on the entity.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- index: zero-based index to test
print(DoesEntityTextEntryExist(PlayerPedId(), index))
```
