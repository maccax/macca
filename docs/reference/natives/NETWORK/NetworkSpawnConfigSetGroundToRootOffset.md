---
name: NetworkSpawnConfigSetGroundToRootOffset
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkSpawnConfigSetGroundToRootOffset

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the ground-to-root offset when local spawn configuration is active and available.

```lua
NetworkSpawnConfigSetGroundToRootOffset(rootOffset: number): void
```

## Parameters

- `rootOffset` (number): Vertical ground-to-root offset. The scale and valid interval are not confirmed yet.

## Returns

No return value.

## Notes

Client only.

See also: NetworkSpawnConfigSetFlags, NetworkSpawnConfigSetTuningFloat, NetworkSpawnConfigSetLevelWaterDepth
