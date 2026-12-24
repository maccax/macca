---
name: GetNavmeshRouteResult
kind: native
category: TASK
status: stable
confidence: strong
---

# GetNavmeshRouteResult

Returns the result code of the ped's navigation route request.

```lua
GetNavmeshRouteResult(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

The result code of the ped's navigation route request.

## Notes

Client only. A ped without a matching route can return 0. Another branch returns 3. The remaining codes need behavioural confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so. After TaskGoToEntity: 1 while the ped looks for its way, 3 once it has it and walks (seen in game on 24/12/2026).

## Example

```lua
print(GetNavmeshRouteResult(PlayerPedId()))
```
