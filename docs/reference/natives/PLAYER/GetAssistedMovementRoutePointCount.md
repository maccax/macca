---
name: GetAssistedMovementRoutePointCount
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, segmentOut = GetAssistedMovementRoutePointCount()
print(result, segmentOut)
```
