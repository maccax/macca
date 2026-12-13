---
name: NetworkGetEntityIsNetworked
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkGetEntityIsNetworked

Tests network registration. Every entity returns false in single-player.

```lua
NetworkGetEntityIsNetworked(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity being inspected or acted on. Use a current entity handle.

## Returns

Always false in single-player.

## Notes

Client only.

See also: NetworkHasControlOfNetworkId, NetworkRequestControlOfNetworkId, NetworkGetPlayerOwnerOfNetworkId, SetNetworkIdExistsOnAllMachines, NetworkUnregisterNetworkedEntity
