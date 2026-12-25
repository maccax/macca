---
name: SetPedCanBeKnockedOffVehicle
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedCanBeKnockedOffVehicle

Chooses how easily a ped falls off a motorcycle when it hits something.

```lua
SetPedCanBeKnockedOffVehicle(ped: Ped, knockOffMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `knockOffMode` (integer): 0: falls as usual. 1: never falls (measured). 2 should make it fall more easily and 3 less easily, not measured. 4: not known.

## Returns

No return value.

## Notes

Client only. Measured in game on 25/12/2026, half the riders of one race with each mode: with 0, two falls out of six collisions; with 1, none out of eight.

## Example

```lua
-- A race: nobody leaves the saddle
SetPedCanBeKnockedOffVehicle(PlayerPedId(), 1)
```

See also: DoesEntityExist, IsEntityAPed
