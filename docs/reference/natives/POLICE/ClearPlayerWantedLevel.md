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

No return value.

## Notes

Client only.

## Example

```lua
ClearPlayerWantedLevel(PlayerPedId())
```

See also: GetPlayerWantedLevel, AbsolvePedByFaction
