---
name: SwitchState
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SwitchState

Reads the current phase of the player-character switch.

```lua
SwitchState(): integer
```

## Returns

Player switch phase code. Values are compared with 0, 1, 2 and 5. Phase names are unconfirmed.

## Notes

Client only.

See also: StartPlayerTeleportSwitch, StopPlayerSwitch
