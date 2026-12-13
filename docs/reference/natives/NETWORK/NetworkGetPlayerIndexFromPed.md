---
name: NetworkGetPlayerIndexFromPed
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkGetPlayerIndexFromPed

Resolves a ped to a player slot. In single-player the player ped yields 0 and a missing or non-player ped yields 255.

```lua
NetworkGetPlayerIndexFromPed(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.

## Returns

0 for the local player, 255 for an unassigned slot.

## Notes

Client only.

See also: NetworkGetPlayerFromGamerHandle, NetworkIsPlayerActive, NetworkIsPlayerAParticipant, NetworkIsPlayerIndexValid
