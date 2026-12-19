---
name: IsPlayerTargettingAnything
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerTargettingAnything

Checks whether the player is targeting anything.

```lua
IsPlayerTargettingAnything(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the player is targeting anything, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerTargettingAnything(0))
```

See also: GetPlayerIndex
