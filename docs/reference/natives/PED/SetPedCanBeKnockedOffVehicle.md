---
name: SetPedCanBeKnockedOffVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCanBeKnockedOffVehicle

Selects how the ped can be knocked off a vehicle.

```lua
SetPedCanBeKnockedOffVehicle(ped: Ped, knockOffMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `knockOffMode` (integer): Knock-off mode, 0 through 4. The effect of each mode has not been mapped. Observed values include 0, 1, 3.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCanBeKnockedOffVehicle(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
