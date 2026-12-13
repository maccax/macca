---
name: AddPedStayOutVolume
kind: native
category: PED
status: experimental
confidence: strong
---

# AddPedStayOutVolume

Registers an exclusion volume for the ped and returns zero.

```lua
AddPedStayOutVolume(ped: Ped, volumeId: integer): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `volumeId` (integer): Handle of an existing spatial volume.

## Returns

Zero on this version, including after registering a volume.

## Notes

Client only.

See also: RemovePedStayOutVolume
