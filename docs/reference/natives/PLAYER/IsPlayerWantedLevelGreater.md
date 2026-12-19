---
name: IsPlayerWantedLevelGreater
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsPlayerWantedLevelGreater

Tests whether the player ped's wanted level strictly exceeds the threshold.

```lua
IsPlayerWantedLevelGreater(playerPed: Ped, wantedLevel: integer): boolean
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `wantedLevel` (integer): Wanted-level value or threshold in the game's wanted-level scale. Observed values include 0, 1, 4.

## Returns

true if the player ped's current wanted level is strictly greater than wantedLevel.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerWantedLevelGreater(PlayerPedId(), 0))
```

See also: GetWantedLevelThreshold, SetMaxWantedLevel2
