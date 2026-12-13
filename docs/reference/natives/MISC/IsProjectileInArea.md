---
name: IsProjectileInArea
kind: native
category: MISC
status: experimental
confidence: probable
---

# IsProjectileInArea

Checks for projectiles within the specified world-space bounds.

```lua
IsProjectileInArea(lowerCorner: vector3, upperCorner: vector3, playerOnly: boolean): boolean
```

## Parameters

- `lowerCorner` (vector3): Corner defining one extreme of the world-space query box.
- `upperCorner` (vector3): Corner defining one extreme of the world-space query box.
- `playerOnly` (boolean): Candidate ownership filter restricting the query to the player.

## Returns

Checks for projectiles within the specified world-space bounds.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
