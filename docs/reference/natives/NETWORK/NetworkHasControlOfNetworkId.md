---
name: NetworkHasControlOfNetworkId
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkHasControlOfNetworkId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reports control of the supplied network ID. The single-player implementation always returns true.

```lua
NetworkHasControlOfNetworkId(networkId: integer): boolean
```

## Parameters

- `networkId` (integer): Network object identifier. Its value is ignored by this single-player implementation.

## Returns

Always true in single-player.

## Notes

Client only.

See also: NetworkRequestControlOfNetworkId, NetworkGetEntityIsNetworked, NetworkGetEntityOwner, SetNetworkIdExistsOnAllMachines, NetworkUnregisterNetworkedEntity
