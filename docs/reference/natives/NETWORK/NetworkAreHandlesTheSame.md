---
name: NetworkAreHandlesTheSame
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkAreHandlesTheSame

Compares two valid serialized gamer identities locally. The comparison works independently of a session.

```lua
NetworkAreHandlesTheSame(firstHandle: GamerHandle input, secondHandle: GamerHandle input): boolean
```

## Parameters

- `firstHandle` (GamerHandle input): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.
- `secondHandle` (GamerHandle input): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.

## Returns

True if the two identities refer to the same gamer.

## Notes

A compatible binding for the game object or writable output is required.

See also: NetworkHashFromGamerHandle, NetworkIsHandleValid, NetworkHandleFromPlayer, NetworkGetLocalHandle, NetworkHandleFromMemberId, NetworkHandleFromUserId
