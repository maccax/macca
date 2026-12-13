---
name: NetworkHandleFromPlayer
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkHandleFromPlayer

Writes the local profile identity when available. Single-player ignores the supplied player index.

```lua
NetworkHandleFromPlayer(playerIndex: uint32, handleOut: GamerHandle output): void
```

## Parameters

- `playerIndex` (uint32): Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.
- `handleOut` (GamerHandle output): Writable destination for the serialized gamer identity. Its storage must be provided by the identity system.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: NetworkHashFromGamerHandle, NetworkIsHandleValid, NetworkGetLocalHandle, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
