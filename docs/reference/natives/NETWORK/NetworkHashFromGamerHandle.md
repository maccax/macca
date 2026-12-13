---
name: NetworkHashFromGamerHandle
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkHashFromGamerHandle

Hashes a serialized gamer identity locally. A valid identity record is required even in single-player.

```lua
NetworkHashFromGamerHandle(gamerHandle: GamerHandle input): Hash
```

## Parameters

- `gamerHandle` (GamerHandle input): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.

## Returns

32-bit hash of the validated gamer identity.

## Notes

A compatible binding for the game object or writable output is required.

See also: NetworkIsHandleValid, NetworkHandleFromPlayer, NetworkGetLocalHandle, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
