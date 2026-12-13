---
name: IsPedInWrithe
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsPedInWrithe

Checks whether the ped is in a wounded writhing state.

```lua
IsPedInWrithe(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is in a wounded writhing state, otherwise false.

## Notes

Client only.

See also: IsPedFatallyInjured, IsPedGettingUp
