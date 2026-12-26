---
name: NetworkIsPlayerIndexValid
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkIsPlayerIndexValid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests the numerical player index. Values from 0 through 31 pass even without a connected player.

```lua
NetworkIsPlayerIndexValid(playerIndex: uint32): boolean
```

## Parameters

- `playerIndex` (uint32): Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.

## Returns

True for low-byte values 0-31.

## Notes

Client only.

See also: NetworkGetPlayerIndexFromPed, NetworkGetPlayerFromGamerHandle, NetworkIsPlayerActive, NetworkIsPlayerAParticipant
