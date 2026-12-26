---
name: CanEntityCarryMoreItems
kind: native
category: ENTITY
status: stable
confidence: strong
---

# CanEntityCarryMoreItems

Checks whether the counted items are below the entity's carrying limit of two or four.

```lua
CanEntityCarryMoreItems(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Existing world entity.

## Returns

True if the item count is below the entity's carrying limit of two or four.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CanEntityCarryMoreItems(PlayerPedId()))
```
