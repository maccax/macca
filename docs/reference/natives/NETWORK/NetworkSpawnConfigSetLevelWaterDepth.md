---
name: NetworkSpawnConfigSetLevelWaterDepth
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkSpawnConfigSetLevelWaterDepth

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Stores a water-depth class when local spawn configuration is active and available.

```lua
NetworkSpawnConfigSetLevelWaterDepth(depthLevel: uint32): void
```

## Parameters

- `depthLevel` (uint32): Depth class stored as an unsigned byte. The correspondence with water depth is not confirmed yet.

## Returns

No return value.

See also: NetworkSpawnConfigSetFlags, NetworkSpawnConfigSetGroundToRootOffset, NetworkSpawnConfigSetTuningFloat
