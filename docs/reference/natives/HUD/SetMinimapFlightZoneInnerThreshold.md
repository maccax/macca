---
name: SetMinimapFlightZoneInnerThreshold
kind: native
category: HUD
status: stable
confidence: strong
---

# SetMinimapFlightZoneInnerThreshold

Sets the inner threshold of the flight zone shown on the minimap.

```lua
SetMinimapFlightZoneInnerThreshold(threshold: number): void
```

## Parameters

- `threshold` (number): Inner flight zone threshold, observed values are 0 and 120.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMinimapFlightZoneInnerThreshold(1.0)
```
