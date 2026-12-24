---
name: ResetPlayerInputGait
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Only the local player (PlayerId()) counts. Beyond that, nothing happens.

## Example

```lua
ResetPlayerInputGait(PlayerId())
```

See also: GetPlayerIndex
