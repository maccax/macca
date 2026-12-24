---
name: ResetPlayerHealthRechargeOverride
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ResetPlayerHealthRechargeOverride

Clears the player's health recharge override and restores the profile setting.

```lua
ResetPlayerHealthRechargeOverride(player: uint32): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPlayerHealthRechargeOverride(PlayerId())
```
