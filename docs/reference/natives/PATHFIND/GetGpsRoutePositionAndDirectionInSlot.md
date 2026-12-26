---
name: GetGpsRoutePositionAndDirectionInSlot
kind: native
category: PATHFIND
status: experimental
confidence: verified
---

# GetGpsRoutePositionAndDirectionInSlot

Reads a position and travel direction from the selected route slot.

```lua
GetGpsRoutePositionAndDirectionInSlot(slot: integer, offset: bytes[8], option: integer): (vector3, vector3)
```

## Parameters

- `slot` (integer): Active route slot from zero to three.
- `offset` (bytes[8]): Indirect floating-point offset, unit not confirmed yet.
- `option` (integer): Only the low bit is passed, use zero or one.

## Returns

- `position` (vector3): Not described yet.
- `direction` (vector3): Not described yet.

## Notes

Client only.
