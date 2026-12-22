---
name: StartPlayerSwitchBetweenCoords
kind: native
category: SHAPETEST
status: experimental
confidence: strong
---

# StartPlayerSwitchBetweenCoords

Starts a player transition between two positions when the mode allows it.

```lua
StartPlayerSwitchBetweenCoords(settings: bytes[64]): void
```

## Parameters

- `settings` (bytes[64]): Two vectors, sixteen reserved bytes, angle in radians, two switches, two reserved bytes, flags and mode. Mode three is rejected.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
StartPlayerSwitchBetweenCoords(settings)
```
