---
name: ObjToNet
kind: function
category: NETWORK
status: stable
confidence: verified
---

# ObjToNet

Gives the network ID of an object: the same number for every player.

```lua
ObjToNet(object: Object): integer
```

## Parameters

- `object` (Object): The object.

## Returns

Its network ID, or 0 when only your game has it.

## Notes

Client and server. The short name of NetworkGetNetworkIdFromEntity. Seen in game on 20/12/2026.

## Example

```lua
-- client: the server learns which object this is
local function tellServer(object)
    TriggerServerEvent('props:new', ObjToNet(object))
end
```

See also: NetworkGetNetworkIdFromEntity, NetworkGetEntityFromNetworkId
