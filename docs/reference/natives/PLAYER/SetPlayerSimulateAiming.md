---
name: SetPlayerSimulateAiming
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerSimulateAiming

Controls simulated aiming input for the player.

```lua
SetPlayerSimulateAiming(player: uint32, enabled: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Client only.

See also: GetPlayerIndex
