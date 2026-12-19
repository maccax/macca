---
name: SetPlayerPedLawFlag23
kind: native
category: LAW
status: stable
confidence: verified
---

# SetPlayerPedLawFlag23

Changes a law enforcement flag for the player ped. Its effect on investigations is unknown.

```lua
SetPlayerPedLawFlag23(playerPed: Ped, enabled: boolean): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerPedLawFlag23(PlayerPedId(), true)
```

See also: AreLawPedsEnabledForTrain, IsGuardPedInvestigating
