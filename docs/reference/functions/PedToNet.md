---
name: PedToNet
kind: function
category: NETWORK
status: stable
confidence: verified
---

# PedToNet

Gives the network ID of a ped: the same number for every player.

```lua
PedToNet(ped: Ped): integer
```

## Parameters

- `ped` (Ped): The ped.

## Returns

Its network ID, or 0 when only your game has it.

## Notes

Client and server. The short name of NetworkGetNetworkIdFromEntity. Seen in game on 20/12/2026.

## Example

```lua
-- client: the server learns which character this is
local function tellServer(ped)
    TriggerServerEvent('guards:new', PedToNet(ped))
end
```

See also: NetworkGetNetworkIdFromEntity, NetworkGetEntityFromNetworkId
