---
name: NetworkIsPlayerAParticipant
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkIsPlayerAParticipant

Tests the participant slot. In single-player only index 0 returns true.

```lua
NetworkIsPlayerAParticipant(playerIndex: uint32): boolean
```

## Parameters

- `playerIndex` (uint32): Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.

## Returns

True when the low byte of playerIndex is zero. Among valid slots, only slot 0 passes.

## Notes

Client only.

See also: NetworkGetPlayerIndexFromPed, NetworkGetPlayerFromGamerHandle, NetworkIsPlayerActive, NetworkIsPlayerIndexValid
