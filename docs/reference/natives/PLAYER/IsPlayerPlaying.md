---
name: IsPlayerPlaying
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerPlaying

Checks whether the indexed player is in the playing state.

```lua
IsPlayerPlaying(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the indexed player is in the playing state, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerPlaying(0))
```

See also: GetPlayerIndex
