---
name: SimulatedRouteCreate
kind: native
category: PATH
status: experimental
confidence: strong
---

# SimulatedRouteCreate

Creates a simulated route between two world positions and returns its handle.

```lua
SimulatedRouteCreate(start: vector3, destination: vector3): integer
```

## Parameters

- `start` (vector3): Starting point in world coordinates.
- `destination` (vector3): Endpoint in world coordinates.

## Returns

The newly allocated simulated route handle.

## Notes

Client only.

See also: SimulatedRouteDelete, SimulatedRouteIsLoaded
