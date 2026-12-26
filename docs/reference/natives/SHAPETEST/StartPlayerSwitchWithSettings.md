---
name: StartPlayerSwitchWithSettings
kind: native
category: SHAPETEST
status: experimental
confidence: strong
---

# StartPlayerSwitchWithSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts a switch between two peds using flags and an extra setting.

```lua
StartPlayerSwitchWithSettings(settings: bytes[40]): void
```

## Parameters

- `settings` (bytes[40]): Two sixteen-byte ped handles, then a four-byte mask and a four-byte mode.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
StartPlayerSwitchWithSettings(settings)
```
