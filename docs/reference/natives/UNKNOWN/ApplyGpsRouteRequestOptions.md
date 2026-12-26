---
name: ApplyGpsRouteRequestOptions
kind: native
category: UNKNOWN
status: experimental
confidence: probable
---

# ApplyGpsRouteRequestOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies options from a GPS route request.

```lua
ApplyGpsRouteRequestOptions(gpsRequestRef: int64): int64
```

## Parameters

- `gpsRequestRef` (int64): Writable cell holding a managed GPS request.

## Returns

Applies options from a GPS route request.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- gpsRequestRef: writable cell holding a managed GPS request
print(ApplyGpsRouteRequestOptions(gpsRequestRef))
```
