---
name: NetworkGetLocalHandle
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkGetLocalHandle

Writes the local gamer identity when a local profile is available. With no profile the destination is untouched.

```lua
NetworkGetLocalHandle(handleOut: GamerHandle output): void
```

## Parameters

- `handleOut` (GamerHandle output): Writable destination for the serialized gamer identity. Its storage must be provided by the identity system.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: NetworkHashFromGamerHandle, NetworkIsHandleValid, NetworkHandleFromPlayer, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
