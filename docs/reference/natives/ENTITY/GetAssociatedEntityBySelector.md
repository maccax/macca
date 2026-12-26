---
name: GetAssociatedEntityBySelector
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetAssociatedEntityBySelector

Returns the linked entity for a selector, or an empty reference.

```lua
GetAssociatedEntityBySelector(entity: Entity, selector: integer): Entity
```

## Parameters

- `entity` (Entity): Entity to use.
- `selector` (integer): Operation selector, exact meaning not confirmed yet.

## Returns

The entity linked to the selector, or an empty reference.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAssociatedEntityBySelector(PlayerPedId(), 0))
```
