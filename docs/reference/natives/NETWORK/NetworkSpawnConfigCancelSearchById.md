---
name: NetworkSpawnConfigCancelSearchById
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSpawnConfigCancelSearchById

Cancels an ongoing network spawn point search.

```lua
NetworkSpawnConfigCancelSearchById(searchId: integer): void
```

## Parameters

- `searchId` (integer): Search identifier assigned by the network spawn manager.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- searchId: search identifier assigned by the network spawn manager
NetworkSpawnConfigCancelSearchById(searchId)
```
