---
name: NetworkSpawnConfigCancelSearchById
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSpawnConfigCancelSearchById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
