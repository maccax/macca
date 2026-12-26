---
name: ComputePedMoveBlendRatioForMaxSpeed
kind: native
category: PED
status: stable
confidence: strong
---

# ComputePedMoveBlendRatioForMaxSpeed

Computes a movement blend ratio for the requested maximum speed.

```lua
ComputePedMoveBlendRatioForMaxSpeed(ped: Ped, speed: number): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `speed` (number): Movement speed used by this calculation or simulated input. The unit is not confirmed yet.

## Returns

Movement blend ratio for the requested maximum speed.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ComputePedMoveBlendRatioForMaxSpeed(PlayerPedId(), 1.0))
```

See also: DoesEntityExist, IsEntityAPed
