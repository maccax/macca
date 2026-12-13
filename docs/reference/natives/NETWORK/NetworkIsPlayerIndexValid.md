---
name: NetworkIsPlayerIndexValid
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkIsPlayerIndexValid

Tests the numerical player index. Values from 0 through 31 pass even without a connected player.

```lua
NetworkIsPlayerIndexValid(playerIndex: uint32): boolean
```

## Parameters

- `playerIndex` (uint32): Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.

## Returns

True for low-byte values 0 to 31.

## Notes

Client only.

See also: NetworkGetPlayerIndexFromPed, NetworkGetPlayerFromGamerHandle, NetworkIsPlayerActive, NetworkIsPlayerAParticipant
