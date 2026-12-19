---
name: SimulatedRouteIsLoaded
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SimulatedRouteIsLoaded(0))
```

See also: SimulatedRouteDelete, SimulatedRouteCreate
