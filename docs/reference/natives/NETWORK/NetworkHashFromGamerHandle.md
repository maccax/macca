---
name: NetworkHashFromGamerHandle
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkHashFromGamerHandle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Hashes a serialized gamer identity locally. A valid identity record is required even in single-player.

```lua
NetworkHashFromGamerHandle(gamerHandle: bytes[16]): Hash
```

## Parameters

- `gamerHandle` (bytes[16]): Serialized gamer identity supplied by the identity system. Requires a compatible identity object.

## Returns

32-bit hash of the validated gamer identity.

See also: NetworkIsHandleValid, NetworkHandleFromPlayer, NetworkGetLocalHandle, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
