---
name: RemoveCircularZone
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# RemoveCircularZone

Removes a circle by matching its center and radius in the list. The effect of these zones is unknown.

```lua
RemoveCircularZone(x: number, y: number, radius: number): void
```

## Parameters

- `x` (number): Center X coordinate.
- `y` (number): Center Y coordinate.
- `radius` (number): Radius used when adding the circle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveCircularZone(1.0, 1.0, 1.0)
```
