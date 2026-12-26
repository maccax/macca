---
name: ForceEntityAiAndAnimationUpdate
kind: native
category: ENTITY
status: stable
confidence: strong
---

# ForceEntityAiAndAnimationUpdate

Requests an immediate AI and animation update for the entity.

```lua
ForceEntityAiAndAnimationUpdate(entity: Entity, updateOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `updateOption` (boolean): Selects the update path. Its effect on animation timing is not confirmed yet. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a parked car nobody uses: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
ForceEntityAiAndAnimationUpdate(PlayerPedId(), true)
```
