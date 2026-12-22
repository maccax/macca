---
name: SetPerscharAlternatePosition
kind: native
category: PED
status: stable
confidence: strong
---

# SetPerscharAlternatePosition

Sets an alternate position for the persistent character.

```lua
SetPerscharAlternatePosition(perschar: Entity, position: vector3): void
```

## Parameters

- `perschar` (Entity): Live persistent character handle.
- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharAlternatePosition(PlayerPedId(), GetEntityCoords(PlayerPedId()))
```
