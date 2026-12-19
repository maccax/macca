---
name: IsPlayerDead
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerDead

Checks whether the indexed player is dead.

```lua
IsPlayerDead(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the indexed player is dead, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerDead(0))
```

See also: GetPlayerIndex
