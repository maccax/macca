---
name: GetPedLastDroppedHat
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedLastDroppedHat

Returns the last hat object dropped by the ped.

```lua
GetPedLastDroppedHat(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the dropped hat object, or 0 when none resolves.

## Notes

Client only.

See also: GetPedRegisterProp
