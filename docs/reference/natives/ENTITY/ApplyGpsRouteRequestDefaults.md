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

The route request reference with default options added to the existing mask.

## Notes

Client only. Called in game without error on 26/12/2026, but a script has no route request to give it yet.

## Example

```lua
print(ApplyGpsRouteRequestDefaults(0))
```
