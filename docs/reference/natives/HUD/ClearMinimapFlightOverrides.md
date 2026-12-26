---
name: ClearMinimapFlightOverrides
kind: native
category: HUD
status: stable
confidence: strong
---

# ClearMinimapFlightOverrides

Clears temporary flight target and flight zone settings on the minimap.

```lua
ClearMinimapFlightOverrides(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearMinimapFlightOverrides()
```
