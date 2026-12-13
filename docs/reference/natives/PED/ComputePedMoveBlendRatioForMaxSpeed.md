---
name: ComputePedMoveBlendRatioForMaxSpeed
kind: native
category: PED
status: experimental
confidence: strong
---

# ComputePedMoveBlendRatioForMaxSpeed

Computes a movement blend ratio for the requested maximum speed.

```lua
ComputePedMoveBlendRatioForMaxSpeed(ped: Ped, speed: number): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `speed` (number): Movement speed used by this calculation or simulated input. The unit is unconfirmed.

## Returns

Movement blend ratio for the requested maximum speed.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
