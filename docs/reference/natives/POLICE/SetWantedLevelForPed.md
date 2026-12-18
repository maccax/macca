---
name: SetWantedLevelForPed
kind: native
category: POLICE
status: stable
confidence: verified
---

# SetWantedLevelForPed

Sets the wanted level for the player character.

```lua
SetWantedLevelForPed(playerPed: Ped, wantedLevel: integer): void
```

## Parameters

- `playerPed` (Ped): Ped controlled by the player. Obtain it with PlayerPedId().
- `wantedLevel` (integer): Wanted stars from 0 through 6.

## Returns

No return value.

## Notes

Client only. Requesting more stars than the current maximum can change the maximum.

## Example

```lua
SetWantedLevelForPed(PlayerPedId(), 2)
```

See also: GetMaxWantedLevel, SetDisablePlayerWantedLevel
