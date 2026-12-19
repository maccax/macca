---
name: ReportPoliceSpottedPlayer
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ReportPoliceSpottedPlayer

Reports that police have spotted the player ped.

```lua
ReportPoliceSpottedPlayer(playerPed: Ped, reportType: integer): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `reportType` (integer): Police spotting report selector.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReportPoliceSpottedPlayer(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
