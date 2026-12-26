---
name: SwitchState
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SwitchState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the current phase of the player-character switch.

```lua
SwitchState(): integer
```

## Returns

Where the change of character is, as a code. Values are compared with 0, 1, 2 and 5. Phase names are not confirmed yet.

## Notes

Client only.

See also: StartPlayerTeleportSwitch, StopPlayerSwitch
