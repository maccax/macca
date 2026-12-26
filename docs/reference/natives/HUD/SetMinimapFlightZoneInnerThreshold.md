---
name: SetMinimapFlightZoneInnerThreshold
kind: native
category: HUD
status: experimental
confidence: strong
---

# SetMinimapFlightZoneInnerThreshold

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the inner threshold of the flight zone shown on the minimap.

```lua
SetMinimapFlightZoneInnerThreshold(threshold: number): void
```

## Parameters

- `threshold` (number): Inner flight zone threshold, observed values are 0 and 120.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetMinimapFlightZoneInnerThreshold(1.0)
```
