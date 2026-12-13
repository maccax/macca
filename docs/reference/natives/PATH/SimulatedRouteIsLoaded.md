---
name: SimulatedRouteIsLoaded
kind: native
category: PATH
status: experimental
confidence: strong
---

# SimulatedRouteIsLoaded

Reports whether a simulated route is loaded.

```lua
SimulatedRouteIsLoaded(route: integer): boolean
```

## Parameters

- `route` (integer): Identifier returned by SimulatedRouteCreate.

## Returns

True if a simulated route is loaded, otherwise false.

## Notes

Client only.

See also: SimulatedRouteDelete, SimulatedRouteCreate
