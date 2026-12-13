---
name: NetworkRequestControlOfNetworkId
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkRequestControlOfNetworkId

Accepts a network control request. In single-player it performs no transfer.

```lua
NetworkRequestControlOfNetworkId(networkId: integer): void
```

## Parameters

- `networkId` (integer): Network object identifier. Its value is ignored by this single-player implementation.

## Returns

No return value.

## Notes

Client only.

See also: NetworkHasControlOfNetworkId, NetworkGetEntityIsNetworked, NetworkGetPlayerOwnerOfNetworkId, SetNetworkIdExistsOnAllMachines, NetworkUnregisterNetworkedEntity
