---
name: NetworkSpawnConfigSetTuningFloat
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSpawnConfigSetTuningFloat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates one float tuning entry if local spawn configuration is active and available.

```lua
NetworkSpawnConfigSetTuningFloat(tuningKey: integer, tuningValue: number): void
```

## Parameters

- `tuningKey` (integer): Selector of the spawn tuning entry. Its enumeration is not confirmed yet.
- `tuningValue` (number): Value to store. Units and range depend on the selected setting.

## Returns

No return value.

See also: NetworkSpawnConfigSetFlags, NetworkSpawnConfigSetGroundToRootOffset, NetworkSpawnConfigSetLevelWaterDepth
