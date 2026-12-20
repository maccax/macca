---
name: GetVehiclePedIsIn
kind: function
category: PED
status: stable
confidence: verified
---

# GetVehiclePedIsIn

Gives the vehicle a ped is in.

```lua
GetVehiclePedIsIn(ped: Ped): Vehicle
```

## Parameters

- `ped` (Ped): The ped.

## Returns

The vehicle, or 0 on foot.

## Notes

Client only. The last vehicle (second argument of the previous game) is not kept by the game: 0 on foot. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local vehicle = GetVehiclePedIsIn(PlayerPedId())
if vehicle ~= 0 then print(GetEntityModel(vehicle)) end
```

See also: GetVehiclePedIsUsing, GetPedInVehicleSeat
