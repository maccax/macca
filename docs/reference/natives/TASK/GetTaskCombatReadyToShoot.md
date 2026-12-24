---
name: GetTaskCombatReadyToShoot
kind: native
category: TASK
status: stable
confidence: strong
---

# GetTaskCombatReadyToShoot

Checks whether the ped's combat task is ready to fire.

```lua
GetTaskCombatReadyToShoot(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped's combat task is ready to fire, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetTaskCombatReadyToShoot(PlayerPedId()))
```
