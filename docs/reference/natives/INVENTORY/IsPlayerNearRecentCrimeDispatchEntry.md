---
name: IsPlayerNearRecentCrimeDispatchEntry
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# IsPlayerNearRecentCrimeDispatchEntry

Checks whether the player is near a recent point in the current crime dispatch. The game supplies the time and distance limits.

```lua
IsPlayerNearRecentCrimeDispatchEntry(playerPed: Ped): boolean
```

## Parameters

- `playerPed` (Ped): Player character to check or change.

## Returns

Checks whether the player is near a recent point in the current crime dispatch. The game supplies the time and distance limits.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerNearRecentCrimeDispatchEntry(PlayerPedId()))
```
