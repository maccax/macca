---
name: ResetWantedLevelDifficulty
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ResetWantedLevelDifficulty

Resets wanted-level difficulty for the player ped.

```lua
ResetWantedLevelDifficulty(playerPed: Ped): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetWantedLevelDifficulty(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
