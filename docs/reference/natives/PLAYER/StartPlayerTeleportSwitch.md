---
name: StartPlayerTeleportSwitch
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# StartPlayerTeleportSwitch

Starts a player switch with teleportation using a prepared transition request.

```lua
StartPlayerTeleportSwitch(switchRequest: switch request input): void
```

## Parameters

- `switchRequest` (switch request input): Prepared player transition request. Target and movement settings must belong to a valid game request.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: SwitchState, StopPlayerSwitch
