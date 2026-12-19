---
name: SimulatedRouteExists
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SimulatedRouteExists(0))
```
