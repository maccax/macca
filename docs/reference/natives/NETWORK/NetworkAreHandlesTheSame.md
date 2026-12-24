---
name: NetworkAreHandlesTheSame
kind: native
category: NETWORK
status: stable
confidence: verified
---

# NetworkAreHandlesTheSame

Compares two valid serialized gamer identities locally. The comparison works independently of a session.

```lua
NetworkAreHandlesTheSame(firstHandle: bytes[16], secondHandle: bytes[16]): boolean
```

## Parameters

- `firstHandle` (bytes[16]): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.
- `secondHandle` (bytes[16]): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.

## Returns

True if the two identities refer to the same gamer.

## Notes

Client only. Checked in game on 19/12/2026: true for the local player compared with themselves.

## Example

```lua
local mine = NetworkHandleFromPlayer(PlayerId())
print(NetworkAreHandlesTheSame(mine, NetworkGetLocalHandle())) -- true
```

See also: NetworkHashFromGamerHandle, NetworkIsHandleValid, NetworkHandleFromPlayer, NetworkGetLocalHandle, NetworkHandleFromMemberId, NetworkHandleFromUserId
