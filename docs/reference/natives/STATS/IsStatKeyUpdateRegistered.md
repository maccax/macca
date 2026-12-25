---
name: IsStatKeyUpdateRegistered
kind: native
category: STATS
status: experimental
confidence: strong
---

# IsStatKeyUpdateRegistered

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
