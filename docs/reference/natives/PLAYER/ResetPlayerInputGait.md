---
name: ResetPlayerInputGait
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ResetPlayerInputGait

Clears the player's simulated movement gait.

```lua
ResetPlayerInputGait(player: uint32): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

No return value.

## Notes

Client only.

See also: GetPlayerIndex
