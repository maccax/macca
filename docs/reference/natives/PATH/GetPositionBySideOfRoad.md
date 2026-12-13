---
name: GetPositionBySideOfRoad
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetPositionBySideOfRoad

Finds a roadside point using a side selector and reports whether the search succeeded.

```lua
GetPositionBySideOfRoad(position: vector3, side: integer, positionOut: out vector3): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `side` (integer): Side-of-road selector. The correspondence between sign and road side is unconfirmed. Observed examples include 0, 0xFFFFFFFF, 1.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
