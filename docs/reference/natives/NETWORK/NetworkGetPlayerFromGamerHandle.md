---
name: NetworkGetPlayerFromGamerHandle
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkGetPlayerFromGamerHandle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

The single-player gamer-to-player lookup always returns the unassigned player index, 255.

```lua
NetworkGetPlayerFromGamerHandle(): uint32
```

## Returns

Always 255 in single-player.

## Notes

Client only. The single-player form omits the unused gamer identity.

See also: NetworkGetPlayerIndexFromPed, NetworkIsPlayerActive, NetworkIsPlayerAParticipant, NetworkIsPlayerIndexValid
