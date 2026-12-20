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
TriggerServerEvent('my:event', VehToNet(vehicle))
```

See also: NetworkGetNetworkIdFromEntity, NetworkGetEntityFromNetworkId
