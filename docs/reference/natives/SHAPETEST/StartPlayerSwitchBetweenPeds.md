---
name: StartPlayerSwitchBetweenPeds
kind: native
category: SHAPETEST
status: experimental
confidence: strong
---

# StartPlayerSwitchBetweenPeds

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
