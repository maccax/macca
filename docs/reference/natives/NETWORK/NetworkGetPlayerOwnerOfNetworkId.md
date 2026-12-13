---
name: NetworkGetPlayerOwnerOfNetworkId
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# NetworkGetPlayerOwnerOfNetworkId

The single-player owner lookup always returns the unassigned player index, 255.

```lua
NetworkGetPlayerOwnerOfNetworkId(ownerSubject: Ped): integer
```

## Parameters

- `ownerSubject` (Ped): The commonly supplied subject is the player ped. Single-player ignores this argument. It may be nil.

## Returns

Always 255 in single-player.

## Notes

The logical input type is provisional. Single-player ignores it.

See also: NetworkHasControlOfNetworkId, NetworkRequestControlOfNetworkId, NetworkGetEntityIsNetworked, SetNetworkIdExistsOnAllMachines, NetworkUnregisterNetworkedEntity
