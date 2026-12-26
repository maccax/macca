---
name: IsStatKeyUpdateRegistered
kind: native
category: STATS
status: experimental
confidence: strong
---

# IsStatKeyUpdateRegistered

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a key is registered for stat updates.

```lua
IsStatKeyUpdateRegistered(statKey: Hash): boolean
```

## Parameters

- `statKey` (Hash): Stat key for the current tracking session.

## Returns

Checks whether a key is registered for stat updates.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- statKey: stat key for the current tracking session
print(IsStatKeyUpdateRegistered(statKey))
```
