---
name: IsPedSwimmingUnderWater
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedSwimmingUnderWater

Checks whether the ped has reached full submersion.

```lua
IsPedSwimmingUnderWater(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true when the ped's submersion level equals 1.0, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedSwimmingUnderWater(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
