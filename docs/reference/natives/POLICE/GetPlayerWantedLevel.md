---
name: GetPlayerWantedLevel
kind: native
category: POLICE
status: stable
confidence: verified
---

# GetPlayerWantedLevel

Returns the wanted level of the player character, in stars.

```lua
GetPlayerWantedLevel(playerPed: Ped): integer
```

## Parameters

- `playerPed` (Ped): Ped controlled by the player. Obtain it with PlayerPedId().

## Returns

The wanted level of the player character, in stars.

## Notes

Client only.

## Example

```lua
print(GetPlayerWantedLevel(PlayerPedId()))
```

See also: SetEveryoneIgnorePlayer, ClearPlayerWantedLevel
