---
name: NetworkIsHandleValid
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkIsHandleValid

Validates the contents of a serialized gamer identity locally. No session is required.

```lua
NetworkIsHandleValid(gamerHandle: GamerHandle input): boolean
```

## Parameters

- `gamerHandle` (GamerHandle input): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.

## Returns

True if the identity record passes the local validity checks.

## Notes

A compatible binding for the game object or writable output is required.

See also: NetworkHashFromGamerHandle, NetworkHandleFromPlayer, NetworkGetLocalHandle, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
