---
name: IsPlayerFreeFocusing
kind: native
category: PLAYER
status: experimental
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

Client only.

See also: GetPlayerIndex
