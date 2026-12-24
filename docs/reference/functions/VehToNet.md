---
name: VehToNet
kind: function
category: NETWORK
status: stable
confidence: verified
---

# VehToNet

Gives the network ID of a vehicle: the same number for every player.

```lua
VehToNet(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): The vehicle.

## Returns

Its network ID, or 0 when only your game has it.

## Notes

Client and server. The short name of NetworkGetNetworkIdFromEntity. Seen in game on 20/12/2026.

## Example

```lua
-- client: the server learns which car the player drives
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then TriggerServerEvent('garage:driven', VehToNet(car)) end
```

See also: NetworkGetNetworkIdFromEntity, NetworkGetEntityFromNetworkId
