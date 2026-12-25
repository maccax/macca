---
name: GetAssociatedEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetAssociatedEntity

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
