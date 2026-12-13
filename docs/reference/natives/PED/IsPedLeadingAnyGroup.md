---
name: IsPedLeadingAnyGroup
kind: native
category: PED
status: experimental
confidence: probable
---

# IsPedLeadingAnyGroup

Checks whether the ped leads a group.

```lua
IsPedLeadingAnyGroup(ped: Ped, groupOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `groupOption` (boolean): Additional group switch. The effect of each state is unresolved.

## Returns

true if the ped leads a group, otherwise false.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
