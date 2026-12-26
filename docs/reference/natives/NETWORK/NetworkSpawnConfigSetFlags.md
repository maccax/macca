---
name: NetworkSpawnConfigSetFlags
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSpawnConfigSetFlags

Stores spawn configuration flags only when the local spawn configuration is active and available. Otherwise it has no effect.

```lua
NetworkSpawnConfigSetFlags(spawnFlags: uint32): void
```

## Parameters

- `spawnFlags` (uint32): Spawn configuration bit mask. Only the low eight bits are stored. Individual flags are not confirmed yet.

## Returns

No return value.

## Notes

Client only.

See also: NetworkSpawnConfigSetGroundToRootOffset, NetworkSpawnConfigSetTuningFloat, NetworkSpawnConfigSetLevelWaterDepth
