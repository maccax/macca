---
name: IsPedSprinting
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsPedSprinting

Checks whether the ped is sprinting.

```lua
IsPedSprinting(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is sprinting, otherwise false.

## Notes

Client only.

See also: IsPedStrafing, IsPedRunning
