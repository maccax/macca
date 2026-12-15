---
name: EnableDispatchLaw2
kind: native
category: LAW
status: stable
confidence: probable
---

# EnableDispatchLaw2

Allows or stops the police backup sent to the player.

```lua
EnableDispatchLaw2(playerPed: Ped, enabled: boolean): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `enabled` (boolean): false: no police backup is sent to this player; true: the game sends it again.

## Returns

No return value.

## Notes

Client only. Repeat it from time to time: a game mission can turn backup on again. macca-world does it every second when world_policeDispatch is 0 (or follows a ceiling of 0). Checked in game on 15/12/2026.

## Example

```lua
EnableDispatchLaw2(PlayerPedId(), false) -- no police backup is sent to the player
```

See also: SetCustomLawDispatchResponse, CreateLawDispatchResponseForCoords, ForceLawOnLocalPlayerImmediately
