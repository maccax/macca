---
name: IsEntityInElevator
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityInElevator

Checks whether the entity appears in the elevator's main occupant list.

```lua
IsEntityInElevator(elevator: Hash, entity: Entity): boolean
```

## Parameters

- `elevator` (Hash): World elevator key.
- `entity` (Entity): Live world entity.

## Returns

True if the entity appears in the elevator's main occupant list.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityInElevator(elevator, PlayerPedId()))
```
