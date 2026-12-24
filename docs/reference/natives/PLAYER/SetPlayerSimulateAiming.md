---
name: SetPlayerSimulateAiming
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerSimulateAiming(PlayerId(), true)
```

See also: GetPlayerIndex
