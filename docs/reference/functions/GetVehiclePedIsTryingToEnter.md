---
name: GetVehiclePedIsTryingToEnter
kind: function
category: PED
status: stable
confidence: strong
---

# GetVehiclePedIsTryingToEnter

Gives the vehicle a ped is getting into.

```lua
GetVehiclePedIsTryingToEnter(ped: Ped): Vehicle
```

## Parameters

- `ped` (Ped): The ped.

## Returns

The vehicle, or 0.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(GetVehiclePedIsTryingToEnter(PlayerPedId()))
```

See also: GetVehiclePedIsEntering
