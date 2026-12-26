---
name: PrepareMetroRouteFromPoints
kind: native
category: PED
status: experimental
confidence: verified
---

# PrepareMetroRouteFromPoints

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Prepares one or two points for a metro route. Returns false for a zero first point or a failed step.

```lua
PrepareMetroRouteFromPoints(metroPair: bytes[32]): boolean
```

## Parameters

- `metroPair` (bytes[32]): Two sixteen-byte aligned vectors. The first must be nonzero. The second can be zero.

## Returns

Prepares one or two points for a metro route. Returns false for a zero first point or a failed step.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
PrepareMetroRouteFromPoints(metroPair)
```
