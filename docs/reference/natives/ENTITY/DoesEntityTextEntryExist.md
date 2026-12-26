---
name: DoesEntityTextEntryExist
kind: native
category: ENTITY
status: stable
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

True if the entity has a text entry at that index.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityTextEntryExist(PlayerPedId(), 0))
```
