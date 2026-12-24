---
name: KnockPedOffVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# KnockPedOffVehicle

Requests that the ped be knocked off its vehicle.

```lua
KnockPedOffVehicle(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
KnockPedOffVehicle(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
