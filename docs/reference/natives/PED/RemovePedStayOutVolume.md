---
name: RemovePedStayOutVolume
kind: native
category: PED
status: experimental
confidence: strong
---

# RemovePedStayOutVolume

Removes an exclusion volume from the ped.

```lua
RemovePedStayOutVolume(ped: Ped, volumeId: integer): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `volumeId` (integer): Handle of an existing spatial volume.

## Returns

Whether the requested change was accepted.

## Notes

Client only.

See also: AddPedStayOutVolume
