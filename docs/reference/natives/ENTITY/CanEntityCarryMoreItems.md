---
name: CanEntityCarryMoreItems
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# CanEntityCarryMoreItems

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the counted items are below the entity's carrying limit of two or four.

```lua
CanEntityCarryMoreItems(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Existing world entity.

## Returns

Checks whether the counted items are below the entity's carrying limit of two or four.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(CanEntityCarryMoreItems(PlayerPedId()))
```
