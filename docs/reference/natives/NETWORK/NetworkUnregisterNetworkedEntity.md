---
name: NetworkUnregisterNetworkedEntity
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkUnregisterNetworkedEntity

The single-player network unregister operation has no effect on a world entity.

```lua
NetworkUnregisterNetworkedEntity(): void
```

## Returns

No return value.

## Notes

Client only.

See also: NetworkHasControlOfNetworkId, NetworkRequestControlOfNetworkId, NetworkGetEntityIsNetworked, NetworkGetPlayerOwnerOfNetworkId, SetNetworkIdExistsOnAllMachines
