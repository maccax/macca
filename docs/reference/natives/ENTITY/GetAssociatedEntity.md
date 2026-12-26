---
name: GetAssociatedEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetAssociatedEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the default associated entity or an empty reference.

```lua
GetAssociatedEntity(entity: Entity): Entity
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

Returns the default associated entity or an empty reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetAssociatedEntity(PlayerPedId()))
```
