---
name: NetworkHandleFromUserId
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkHandleFromUserId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Converts a user ID locally and passes the result to gamer-handle serialization.

```lua
NetworkHandleFromUserId(userId: identity string object, handleOut: GamerHandle output): void
```

## Parameters

- `userId` (identity string object): Game-managed text object holding the identifier. A plain Lua string has a different representation.
- `handleOut` (GamerHandle output): Writable destination for the serialized gamer identity. Its storage must be provided by the identity system.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: NetworkHashFromGamerHandle, NetworkIsHandleValid, NetworkHandleFromPlayer, NetworkGetLocalHandle, NetworkAreHandlesTheSame, NetworkHandleFromMemberId
