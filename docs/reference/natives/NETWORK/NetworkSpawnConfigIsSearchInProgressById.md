---
name: NetworkSpawnConfigIsSearchInProgressById
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSpawnConfigIsSearchInProgressById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
