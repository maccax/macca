---
name: NetworkDoesNetworkIdExist
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkDoesNetworkIdExist

Tells whether an entity with this network ID is here.

```lua
NetworkDoesNetworkIdExist(networkId: integer): boolean
```

## Parameters

- `networkId` (integer): A network ID.

## Returns

true when the entity is in this game, or known to the server.

## Notes

Client and server.

## Example

```lua
if NetworkDoesNetworkIdExist(networkId) then print(NetworkGetEntityFromNetworkId(networkId)) end
```

See also: NetworkGetEntityFromNetworkId
