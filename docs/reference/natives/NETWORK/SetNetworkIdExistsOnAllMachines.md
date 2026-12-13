---
name: SetNetworkIdExistsOnAllMachines
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# SetNetworkIdExistsOnAllMachines

Accepts a request to replicate an ID to every machine. It has no effect in single-player.

```lua
SetNetworkIdExistsOnAllMachines(networkId: integer, enabled: boolean): void
```

## Parameters

- `networkId` (integer): Network object identifier. Its value is ignored by this single-player implementation.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only.

See also: NetworkHasControlOfNetworkId, NetworkRequestControlOfNetworkId, NetworkGetEntityIsNetworked, NetworkGetPlayerOwnerOfNetworkId, NetworkUnregisterNetworkedEntity
