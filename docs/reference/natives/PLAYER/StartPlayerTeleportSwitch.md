---
name: StartPlayerTeleportSwitch
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# StartPlayerTeleportSwitch

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts a change of character with teleportation, from a prepared transition request.

```lua
StartPlayerTeleportSwitch(settings: address[64]): void
```

## Parameters

- `settings` (address[64]): 64-byte request aligned to 16 bytes. Two 16-byte blocks precede two 64-bit words, a single-precision number and an integer. Some field roles are unknown.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: SwitchState, StopPlayerSwitch
