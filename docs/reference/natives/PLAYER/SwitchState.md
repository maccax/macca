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

Where the change of character is, as a code. Values are compared with 0, 1, 2 and 5. Phase names are not confirmed yet.

## Notes

Client only.

See also: StartPlayerTeleportSwitch, StopPlayerSwitch
