---
name: ResetMinimapZone
kind: native
category: MAP
status: stable
confidence: verified
---

# ResetMinimapZone

Restores the world zone on the minimap.

```lua
ResetMinimapZone(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetMinimapZone()
```
