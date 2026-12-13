---
name: IsPedClimbingLadder
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedClimbingLadder

Checks whether the ped is climbing a ladder.

```lua
IsPedClimbingLadder(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is climbing a ladder, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
