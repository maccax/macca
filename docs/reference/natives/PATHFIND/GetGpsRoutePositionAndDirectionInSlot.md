---
name: GetGpsRoutePositionAndDirectionInSlot
kind: native
category: PATHFIND
status: experimental
confidence: verified
---

# GetGpsRoutePositionAndDirectionInSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
