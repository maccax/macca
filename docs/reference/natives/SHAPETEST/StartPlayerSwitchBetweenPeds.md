---
name: StartPlayerSwitchBetweenPeds
kind: native
category: SHAPETEST
status: experimental
confidence: strong
---

# StartPlayerSwitchBetweenPeds

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts a switch between two peds if no switch or pending setup blocks it.

```lua
StartPlayerSwitchBetweenPeds(settings: bytes[40]): void
```

## Parameters

- `settings` (bytes[40]): Two sixteen-byte ped handles followed by a four-byte mask.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
StartPlayerSwitchBetweenPeds(settings)
```
