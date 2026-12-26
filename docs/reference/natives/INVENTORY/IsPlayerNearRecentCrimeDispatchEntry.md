---
name: IsPlayerNearRecentCrimeDispatchEntry
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# IsPlayerNearRecentCrimeDispatchEntry

Checks whether the player is near a place the police noted during their current response. Each place carries the moment it was noted, and counts for a limited time from then. The game sets that time and the distance.

```lua
IsPlayerNearRecentCrimeDispatchEntry(playerPed: Ped): boolean
```

## Parameters

- `playerPed` (Ped): Player character to check or change.

## Returns

true when one of these places is both recent and near the player, otherwise false.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerNearRecentCrimeDispatchEntry(PlayerPedId()))
```
