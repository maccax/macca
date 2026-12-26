---
name: SubmitGpsRouteRequest
kind: native
category: HUD
status: experimental
confidence: verified
---

# SubmitGpsRouteRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a prepared GPS route request for the current context.

```lua
SubmitGpsRouteRequest(routeRef: bytes[8]): void
```

## Parameters

- `routeRef` (bytes[8]): Address of the initialized request reference.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- routeRef: address of the initialized request reference
SubmitGpsRouteRequest(routeRef)
```
