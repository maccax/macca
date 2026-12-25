---
name: BindScreenDefinitionToEntity
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# BindScreenDefinitionToEntity

Binds a screen definition to an entity. The call does not return the internal binding result.

```lua
BindScreenDefinitionToEntity(entity: Entity, definitionId: int64, option: boolean): void
```

## Parameters

- `entity` (Entity): Live world entity.
- `definitionId` (int64): Screen definition identifier.
- `option` (boolean): Binding option, false observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- definitionId: screen definition identifier
BindScreenDefinitionToEntity(PlayerPedId(), definitionId, true)
```
