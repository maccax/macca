---
name: TryGetGpsRoutePointInSlot
kind: native
category: HUD
status: experimental
confidence: verified
---

# TryGetGpsRoutePointInSlot

Looks up a GPS route point by slot and index. Writes its position if the point exists.

```lua
TryGetGpsRoutePointInSlot(slot: integer, pointIndex: bytes[8]): (boolean, vector3)
```

## Parameters

- `slot` (integer): GPS route slot.
- `pointIndex` (bytes[8]): Address of the point index.

## Returns

- `result` (boolean): Not described yet.
- `position` (vector3): Not described yet.

## Notes

Client only.

See also: Unnamed_13828
