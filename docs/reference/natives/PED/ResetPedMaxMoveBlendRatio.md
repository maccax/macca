---
name: ResetPedMaxMoveBlendRatio
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPedMaxMoveBlendRatio

Removes the maximum pace set by SetPedMaxMoveBlendRatio: the ped moves at the pace of its tasks again.

```lua
ResetPedMaxMoveBlendRatio(ped: Ped): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.

## Returns

No return value.

## Notes

Client only. On the player or on a ped created by a script, the other players see the change too.

## Example

```lua
SetPedMaxMoveBlendRatio(PlayerPedId(), 1.0)
Wait(5000)
ResetPedMaxMoveBlendRatio(PlayerPedId())
```

See also: SetPedMaxMoveBlendRatio, ResetPedMinMoveBlendRatio
