---
name: WashDecalsInRange
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# WashDecalsInRange

Reduces the opacity of washable decals overlapping the area. Repeated passes can make them invisible.

```lua
WashDecalsInRange(position: vector3, radius: number, amount: number): void
```

## Parameters

- `position` (vector3): World position.
- `radius` (number): Sphere radius.
- `amount` (number): Amount removed per pass, independent of time.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
WashDecalsInRange(position, radius, amount)
```
