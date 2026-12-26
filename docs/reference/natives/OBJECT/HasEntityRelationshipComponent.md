---
name: HasEntityRelationshipComponent
kind: native
category: OBJECT
status: stable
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

True if the entity has a component managing its links to other entities.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasEntityRelationshipComponent(PlayerPedId()))
```
