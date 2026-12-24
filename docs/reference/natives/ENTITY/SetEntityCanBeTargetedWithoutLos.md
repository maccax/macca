---
name: SetEntityCanBeTargetedWithoutLos
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityCanBeTargetedWithoutLos

Controls targeting of this entity without line of sight.

```lua
SetEntityCanBeTargetedWithoutLos(entity: Entity, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetEntityCanBeTargetedWithoutLos(PlayerPedId(), true)
```
