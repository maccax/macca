---
name: NetworkGetLocalHandle
kind: native
category: NETWORK
status: stable
confidence: verified
---

# NetworkGetLocalHandle

Writes the local gamer identity when a local profile is available. With no profile the destination is untouched.

```lua
NetworkGetLocalHandle(): bytes[16]
```

## Returns

- `handleOut` (bytes[16]): 12-byte serialized identity when available.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local handleOut = NetworkGetLocalHandle()
print(handleOut)
```

See also: NetworkHashFromGamerHandle, NetworkIsHandleValid, NetworkHandleFromPlayer, NetworkAreHandlesTheSame, NetworkHandleFromMemberId, NetworkHandleFromUserId
