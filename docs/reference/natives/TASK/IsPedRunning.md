---
name: IsPedRunning
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsPedRunning

Checks whether the ped is running.

```lua
IsPedRunning(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is running, otherwise false.

## Notes

Client only.

See also: IsPedSprinting, IsPedWalking
