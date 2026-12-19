---
name: NetworkHandleFromPlayer
kind: native
category: NETWORK
status: stable
confidence: verified
---

# NetworkHandleFromPlayer

Writes the local profile identity when available. Single-player ignores the supplied player index.

```lua
NetworkHandleFromPlayer(playerIndex: uint32 = 0): bytes[16]
```

## Parameters

- `playerIndex` (uint32): Player slot ignored for the local lookup.

## Returns

- `handleOut` (bytes[16]): 12-byte serialized identity when available.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local handleOut = NetworkHandleFromPlayer()
print(handleOut)
```

See also: NetworkHashFromGamerHandle, NetworkIsHandleValid, NetworkGetLocalHandle, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
