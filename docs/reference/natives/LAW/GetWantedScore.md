---
name: GetWantedScore
kind: native
category: LAW
status: experimental
confidence: verified
---

# GetWantedScore

Reads the player’s wanted score in points. Returns −1 if the law record is unavailable.

```lua
GetWantedScore(playerPed: Ped): integer
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().

## Returns

Wanted score in points, or −1 if unavailable.

## Notes

Client only.
