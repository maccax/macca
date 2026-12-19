---
name: GetWantedScore
kind: native
category: LAW
status: stable
confidence: verified
---

# GetWantedScore

Reads the player's wanted score in points. Returns -1 if the law record is unavailable.

```lua
GetWantedScore(playerPed: Ped): integer
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().

## Returns

Wanted score in points, or -1 if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWantedScore(PlayerPedId()))
```
