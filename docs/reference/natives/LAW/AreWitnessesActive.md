---
name: AreWitnessesActive
kind: native
category: LAW
status: experimental
confidence: strong
---

# AreWitnessesActive

Checks whether witnesses are active for the selected ped’s law situation.

```lua
AreWitnessesActive(playerPed: Ped): boolean
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().

## Returns

True if the applicable witness check is active.

## Notes

Client only.
