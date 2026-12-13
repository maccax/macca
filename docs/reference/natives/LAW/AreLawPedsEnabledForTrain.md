---
name: AreLawPedsEnabledForTrain
kind: native
category: LAW
status: experimental
confidence: probable
---

# AreLawPedsEnabledForTrain

Reads a law-state flag on a ped. Its association with train policing is provisional.

```lua
AreLawPedsEnabledForTrain(playerPed: Ped): boolean
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().

## Returns

Boolean value of the ped’s train-related law flag.

See also: AreAnyLawPedsInvestigating, IsGuardPedInvestigating
