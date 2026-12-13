---
name: SetEveryoneIgnorePlayer
kind: native
category: POLICE
status: stable
confidence: strong
---

# SetEveryoneIgnorePlayer

Controls whether other characters ignore the player character.

```lua
SetEveryoneIgnorePlayer(playerPed: Ped, enabled: boolean): void
```

## Parameters

- `playerPed` (Ped): Ped controlled by the player. Obtain it with PlayerPedId().
- `enabled` (boolean): true makes other characters ignore the player.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetEveryoneIgnorePlayer(PlayerPedId(), true)
```

See also: SetMaxWantedLevel, GetPlayerWantedLevel
