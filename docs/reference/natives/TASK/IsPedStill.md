---
name: IsPedStill
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsPedStill

Checks whether the ped is standing still.

```lua
IsPedStill(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is standing still, otherwise false.

## Notes

Client only.

See also: IsPedWalking, IsPedStopped
