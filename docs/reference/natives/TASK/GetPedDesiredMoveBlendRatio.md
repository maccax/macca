---
name: GetPedDesiredMoveBlendRatio
kind: native
category: TASK
status: stable
confidence: verified
---

# GetPedDesiredMoveBlendRatio

Returns the ped's desired movement blend ratio.

```lua
GetPedDesiredMoveBlendRatio(ped: Ped): number
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

The ped's desired movement blend ratio.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedDesiredMoveBlendRatio(PlayerPedId()))
```
