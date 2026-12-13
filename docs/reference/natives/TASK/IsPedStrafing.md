---
name: IsPedStrafing
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsPedStrafing

Checks whether the ped is moving sideways in a strafe.

```lua
IsPedStrafing(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is moving sideways in a strafe, otherwise false.

## Notes

Client only.

See also: IsPedStopped, IsPedSprinting
