---
name: GetAspectRatio
kind: native
category: DRAW
status: stable
confidence: verified
---

# GetAspectRatio

Reads render width divided by render height.

```lua
GetAspectRatio(): number
```

## Returns

Dimensionless width-to-height ratio of the render surface.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAspectRatio())
```

See also: GetScreenResolution, GetHudScreenPositionFromWorldPosition, GetScreenCoordFromWorldCoord
