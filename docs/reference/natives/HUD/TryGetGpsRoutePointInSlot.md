---
name: TryGetGpsRoutePointInSlot
kind: native
category: HUD
status: experimental
confidence: verified
---

# TryGetGpsRoutePointInSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
