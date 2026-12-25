---
name: SubmitGpsRouteRequest
kind: native
category: HUD
status: experimental
confidence: verified
---

# SubmitGpsRouteRequest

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
