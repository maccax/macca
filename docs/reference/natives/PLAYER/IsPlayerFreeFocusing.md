---
name: IsPlayerFreeFocusing
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerFreeFocusing

Checks whether the player is using free focus.

```lua
IsPlayerFreeFocusing(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the player is using free focus, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerFreeFocusing(0))
```

See also: GetPlayerIndex
