---
name: AddModelToEventMonitor
kind: native
category: EVENT
status: experimental
confidence: probable
---

# AddModelToEventMonitor

Adds a model to the event monitor or updates its two flags.

```lua
AddModelToEventMonitor(modelId: int64, firstFlag: boolean, secondFlag: boolean): void
```

## Parameters

- `modelId` (int64): 64-bit model identifier stored in the monitor.
- `firstFlag` (boolean): First monitor flag. Its effect is unresolved.
- `secondFlag` (boolean): Second monitor flag. Its effect is unresolved.

## Returns

No return value.

## Notes

The monitor holds up to 64 models.
