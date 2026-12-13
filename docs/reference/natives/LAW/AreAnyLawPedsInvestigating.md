---
name: AreAnyLawPedsInvestigating
kind: native
category: LAW
status: experimental
confidence: probable
---

# AreAnyLawPedsInvestigating

Writes a switch on the ped's law record. Its investigation effect is unconfirmed. This call supplies no query result.

```lua
AreAnyLawPedsInvestigating(playerPed: Ped, enabled: boolean): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

See also: AreLawPedsEnabledForTrain, IsGuardPedInvestigating
