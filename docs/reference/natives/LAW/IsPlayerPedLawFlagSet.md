---
name: IsPlayerPedLawFlagSet
kind: native
category: LAW
status: stable
confidence: verified
---

# IsPlayerPedLawFlagSet

Checks a law enforcement flag for the player ped. Its precise role is unknown.

```lua
IsPlayerPedLawFlagSet(playerPed: Ped): boolean
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().

## Returns

Boolean value of the ped's train-related law flag.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerPedLawFlagSet(PlayerPedId()))
```

See also: AreAnyLawPedsInvestigating, IsGuardPedInvestigating
