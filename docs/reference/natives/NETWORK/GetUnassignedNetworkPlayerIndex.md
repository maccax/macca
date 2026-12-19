---
name: GetUnassignedNetworkPlayerIndex
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# GetUnassignedNetworkPlayerIndex

The single-player owner lookup always returns the unassigned player index, 255.

```lua
GetUnassignedNetworkPlayerIndex(): integer
```

## Returns

Always 255 in single-player.

## Notes

The logical input type is provisional. Single-player ignores it.

See also: NetworkHasControlOfNetworkId, NetworkRequestControlOfNetworkId, NetworkGetEntityIsNetworked, SetNetworkIdExistsOnAllMachines, NetworkUnregisterNetworkedEntity
