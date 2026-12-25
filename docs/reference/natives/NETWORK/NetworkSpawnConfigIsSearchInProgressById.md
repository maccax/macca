---
name: NetworkSpawnConfigIsSearchInProgressById
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSpawnConfigIsSearchInProgressById

Checks whether the network spawn point search is in progress.

```lua
NetworkSpawnConfigIsSearchInProgressById(searchId: integer): boolean
```

## Parameters

- `searchId` (integer): Search identifier assigned by the network spawn manager.

## Returns

Checks whether the network spawn point search is in progress.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- searchId: search identifier assigned by the network spawn manager
print(NetworkSpawnConfigIsSearchInProgressById(searchId))
```
