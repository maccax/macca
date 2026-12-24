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

- `status` (uint32): The state of the route, as a code.
- `distance` (number): The distance left.
- `ready` (integer): 1 when the route is ready, otherwise 0.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local status, distance, ready = GetNavmeshRouteDistanceRemaining(PlayerPedId())
print(status, distance, ready)
```
