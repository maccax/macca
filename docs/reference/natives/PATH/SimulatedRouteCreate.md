---
name: SimulatedRouteCreate
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SimulatedRouteCreate(GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId())))
```

See also: SimulatedRouteDelete, SimulatedRouteIsLoaded
