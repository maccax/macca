---
name: HasEntityRelationshipComponent
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# HasEntityRelationshipComponent

Checks for the component that manages this entity's links to other entities.

```lua
HasEntityRelationshipComponent(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Existing world entity.

## Returns

Checks for the component that manages this entity's links to other entities.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasEntityRelationshipComponent(PlayerPedId()))
```
