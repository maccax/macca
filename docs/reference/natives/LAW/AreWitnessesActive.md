---
name: AreWitnessesActive
kind: native
category: LAW
status: stable
confidence: strong
---

# AreWitnessesActive

Checks whether witnesses are active for the selected ped's law situation.

```lua
AreWitnessesActive(playerPed: Ped): boolean
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().

## Returns

True if the applicable witness check is active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AreWitnessesActive(PlayerPedId()))
```
