---
name: NetworkGetEntityIsNetworked
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkGetEntityIsNetworked

Tests network registration. Every entity returns false in single-player.

> In a script, `NetworkGetEntityIsNetworked(...)` is [the function of Macca](../../functions/NetworkGetEntityIsNetworked.md). This page is the native of the game that has the same name.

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
