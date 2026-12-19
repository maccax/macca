---
name: WarpPedOutOfVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# WarpPedOutOfVehicle

Moves the ped out of its vehicle.

```lua
WarpPedOutOfVehicle(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WarpPedOutOfVehicle(PlayerPedId())
```

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, GetVehiclePedIsEntering
