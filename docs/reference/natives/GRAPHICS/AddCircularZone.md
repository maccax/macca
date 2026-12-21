---
name: AddCircularZone
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# AddCircularZone

Adds a circle to a list of five zones. A sixth circle replaces the oldest one. The effect inside each zone is unknown.

```lua
AddCircularZone(x: number, y: number, radius: number): void
```

## Parameters

- `x` (number): Center X coordinate.
- `y` (number): Center Y coordinate.
- `radius` (number): Circle radius, also stored squared.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddCircularZone(1.0, 1.0, 1.0)
```
