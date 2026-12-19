---
name: IsGameTimestampInPast
kind: native
category: CLOCK
status: stable
confidence: strong
---

# IsGameTimestampInPast

Tests whether the supplied game timestamp is strictly earlier than the current game timestamp.

```lua
IsGameTimestampInPast(timestamp: integer): boolean
```

## Parameters

- `timestamp` (integer): Game timestamp to compare with the current game time.

## Returns

True if the supplied game timestamp is strictly earlier than the current game timestamp.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsGameTimestampInPast(0))
```
