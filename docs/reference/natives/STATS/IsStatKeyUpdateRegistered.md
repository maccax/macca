---
name: IsStatKeyUpdateRegistered
kind: native
category: STATS
status: stable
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

True if the key is registered for stat updates.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsStatKeyUpdateRegistered(statKey))
```
