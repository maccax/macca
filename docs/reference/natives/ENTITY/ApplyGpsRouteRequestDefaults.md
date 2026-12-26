---
name: ApplyGpsRouteRequestDefaults
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# ApplyGpsRouteRequestDefaults

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies default settings to an existing route request. Options are added to the existing mask.

```lua
ApplyGpsRouteRequestDefaults(gpsRequestRef: int64): int64
```

## Parameters

- `gpsRequestRef` (int64): Address of an eight-byte cell holding a writable route request reference.

## Returns

Applies default settings to an existing route request. Options are added to the existing mask.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ApplyGpsRouteRequestDefaults(gpsRequestRef)
```
