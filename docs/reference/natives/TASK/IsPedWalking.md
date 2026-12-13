---
name: IsPedWalking
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsPedWalking

Checks whether the ped is walking.

```lua
IsPedWalking(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is walking, otherwise false.

## Notes

Client only.

See also: IsPedRunning, IsPedStill
