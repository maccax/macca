---
name: GetAssistedMovementRoutePointCount
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetAssistedMovementRoutePointCount

Returns the local player's assisted route point count and writes a segment index. Returns -1 if the route is unavailable.

```lua
GetAssistedMovementRoutePointCount(): (integer, integer)
```

## Returns

- `result` (integer): Returns the local player's assisted route point count and writes a segment index. Returns -1 if the route is unavailable.
- `segmentOut` (integer): Zero-based segment index or -1 when no segment qualifies. Output stays unchanged if the route is unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetAssistedMovementRoutePointCount()
```
