---
name: IsPedSittingInAnyVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedSittingInAnyVehicle

Checks whether the ped is seated in a vehicle.

```lua
IsPedSittingInAnyVehicle(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

true if the ped is seated in a vehicle, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsPedSittingInAnyVehicle(PlayerPedId()))
```

See also: GetVehiclePedIsUsing, IsPedEnteringAnyTransport, IsPedOnFoot
