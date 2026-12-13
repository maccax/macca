---
name: GetPedDefensiveVolume
kind: native
category: PED
status: experimental
confidence: probable
---

# GetPedDefensiveVolume

Reads the identifier of a defensive volume assigned to the ped.

```lua
GetPedDefensiveVolume(ped: Ped, areaOption: boolean): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

Identifier of a defensive volume assigned to the ped.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
