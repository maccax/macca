---
name: IsPedInGroup
kind: native
category: PED
status: experimental
confidence: probable
---

# IsPedInGroup

Checks whether the ped belongs to a group.

```lua
IsPedInGroup(ped: Ped, groupOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `groupOption` (boolean): true includes an alternative membership lookup when the primary group lookup fails. Observed values include false.

## Returns

true if the ped belongs to a group, otherwise false.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
