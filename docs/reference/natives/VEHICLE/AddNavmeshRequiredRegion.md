---
name: AddNavmeshRequiredRegion
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# AddNavmeshRequiredRegion

Requests navigation data around the point. Nearby requests with the same radius may be merged.

```lua
AddNavmeshRequiredRegion(x: number, y: number, radius: number): void
```

## Parameters

- `x` (number): Center X coordinate.
- `y` (number): Center Y coordinate.
- `radius` (number): Positive radius capped at 512.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddNavmeshRequiredRegion(1.0, 1.0, 1.0)
```
