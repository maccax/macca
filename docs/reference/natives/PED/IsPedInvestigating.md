---
name: IsPedInvestigating
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedInvestigating

Checks whether the ped is investigating a disturbance.

```lua
IsPedInvestigating(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is investigating a disturbance, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
