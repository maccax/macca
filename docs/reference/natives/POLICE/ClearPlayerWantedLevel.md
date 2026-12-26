---
name: ClearPlayerWantedLevel
kind: native
category: POLICE
status: stable
confidence: verified
---

# ClearPlayerWantedLevel

Clears the local character's wanted level.

```lua
ClearPlayerWantedLevel(playerPed: Ped): void
```

## Parameters

- `playerPed` (Ped): Ped controlled by the player. Obtain it with PlayerPedId().

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
ClearPlayerWantedLevel(PlayerPedId())
```

See also: GetPlayerWantedLevel, AbsolvePedByFaction
