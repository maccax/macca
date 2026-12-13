---
name: GetNavmeshRouteDistanceRemaining
kind: native
category: TASK
status: experimental
confidence: guess
---

# GetNavmeshRouteDistanceRemaining

Reports the remaining route distance and whether a path is available.

```lua
GetNavmeshRouteDistanceRemaining(ped: Ped, distanceOut: out<number>, readyOut: out<boolean>): uint32
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `distanceOut` (out<number>): Writable output for the remaining route distance.
- `readyOut` (out<boolean>): Writable output for the route-ready flag.

## Returns

A route status code. The distance and readiness have separate output parameters.

## Notes

Client only. No Lua binding for this reference layout.

## Example

```lua
-- GetNavmeshRouteDistanceRemaining requires a typed binding for reference arguments.
```
