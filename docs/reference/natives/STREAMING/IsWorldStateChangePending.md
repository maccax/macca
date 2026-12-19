---
name: IsWorldStateChangePending
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsWorldStateChangePending

Checks for a pending world state change, including dependencies. Returns false for a missing record.

```lua
IsWorldStateChangePending(stateKey: Hash): boolean
```

## Parameters

- `stateKey` (Hash): World state key to monitor for changes.

## Returns

true while a state is being put in place. Only seen false in game.

## Notes

Client only. Experimental: call it by its number. Seen in game on 19/12/2026: the barriers of five race tracks appear and disappear, with their collision.

See also: RequestIplHash, RemoveIplHash, IsIplActiveHash
