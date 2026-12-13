---
name: ReportPoliceSpottedPlayer
kind: native
category: PLAYER
status: experimental
confidence: probable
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

Experimental.

See also: DoesEntityExist, IsEntityAPed
