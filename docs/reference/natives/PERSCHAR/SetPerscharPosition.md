---
name: SetPerscharPosition
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# SetPerscharPosition

Passes a position to the persistent character's component in mode zero.

```lua
SetPerscharPosition(character: Entity, position: vector3): void
```

## Parameters

- `character` (Entity): Reference to the persistent character.
- `position` (vector3): Position of the point used by the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharPosition(PlayerPedId(), GetEntityCoords(PlayerPedId()))
```
