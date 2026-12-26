---
name: NetworkIsPlayerActive
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkIsPlayerActive

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks the player slot for activity. Only slot 0 is active in single-player.

> In a script, `NetworkIsPlayerActive(...)` is [the function of Macca](../../functions/NetworkIsPlayerActive.md). This page is the native of the game that has the same name.

```lua
NetworkIsPlayerActive(playerIndex: uint32): boolean
```

## Parameters

- `playerIndex` (uint32): Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.

## Returns

True when the low byte of playerIndex is zero. Among valid slots, only slot 0 passes.

## Notes

Client only.

See also: NetworkGetPlayerIndexFromPed, NetworkGetPlayerFromGamerHandle, NetworkIsPlayerAParticipant, NetworkIsPlayerIndexValid
