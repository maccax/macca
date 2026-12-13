---
name: SimulatedRouteExists
kind: native
category: PATH
status: experimental
confidence: verified
---

# SimulatedRouteExists

Checks for a live simulated route. The invalid handle -1 returns false.

```lua
SimulatedRouteExists(route: integer): boolean
```

## Parameters

- `route` (integer): Identifier returned by SimulatedRouteCreate.

## Returns

True for an existing simulated route, false for an invalid handle.

## Notes

Client only.
