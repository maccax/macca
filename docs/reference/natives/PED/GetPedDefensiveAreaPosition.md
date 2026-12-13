---
name: GetPedDefensiveAreaPosition
kind: native
category: PED
status: experimental
confidence: probable
---

# GetPedDefensiveAreaPosition

Returns a position associated with the defensive area.

```lua
GetPedDefensiveAreaPosition(ped: Ped, areaOption: boolean): vector3
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

World position returned for the selected defensive area.

## Notes

Experimental.

See also: SetPedDefensiveSphereAttachedToEntity, SetPedSphereDefensiveArea, IsPedDefensiveAreaActive, RemovePedDefensiveArea
