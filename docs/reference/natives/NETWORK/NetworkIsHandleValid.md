---
name: NetworkIsHandleValid
kind: native
category: NETWORK
status: stable
confidence: verified
---

# NetworkIsHandleValid

Validates the contents of a serialized gamer identity locally. No session is required.

```lua
NetworkIsHandleValid(gamerHandle: bytes[16]): boolean
```

## Parameters

- `gamerHandle` (bytes[16]): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.

## Returns

True if the identity record passes the local validity checks.

## Notes

Client only. Checked in game on 19/12/2026: true for the local player.

## Example

```lua
print(NetworkIsHandleValid(NetworkHandleFromPlayer(PlayerId())))
```

See also: NetworkHashFromGamerHandle, NetworkHandleFromPlayer, NetworkGetLocalHandle, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
