---
name: GetNavmeshRouteDistanceRemaining
kind: native
category: TASK
status: stable
confidence: verified
---

# GetNavmeshRouteDistanceRemaining

Gets the remaining route distance and whether the route is ready.

```lua
GetNavmeshRouteDistanceRemaining(ped: Ped): (uint32, number, integer)
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

- `status` (uint32): A route status code. The distance and readiness have separate output parameters.
- `distanceOut` (number): Remaining route distance.
- `readyOut` (integer): 32-bit route readiness flag.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local status, distanceOut, readyOut = GetNavmeshRouteDistanceRemaining(PlayerPedId())
print(status, distanceOut, readyOut)
```
