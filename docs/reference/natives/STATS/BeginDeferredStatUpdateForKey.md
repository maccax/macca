---
name: BeginDeferredStatUpdateForKey
kind: native
category: STATS
status: experimental
confidence: probable
---

# BeginDeferredStatUpdateForKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts deferred tracking for a stat key.

```lua
BeginDeferredStatUpdateForKey(statKey: Hash): void
```

## Parameters

- `statKey` (Hash): Stat key for the current tracking session.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- statKey: stat key for the current tracking session
BeginDeferredStatUpdateForKey(statKey)
```
