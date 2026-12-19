---
name: SimulatedRouteDelete
kind: native
category: PATH
status: stable
confidence: strong
---

# SimulatedRouteDelete

Deletes the specified simulated route.

```lua
SimulatedRouteDelete(route: integer): void
```

## Parameters

- `route` (integer): Identifier returned by SimulatedRouteCreate.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SimulatedRouteDelete(0)
```

See also: SimulatedRouteIsLoaded, SimulatedRouteCreate
