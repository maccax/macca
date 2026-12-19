---
name: AddPedStayOutVolume
kind: native
category: PED
status: stable
confidence: strong
---

# AddPedStayOutVolume

Registers up to eight distinct volumes for a ped to avoid. Duplicates and a ninth volume are ignored. The return value is always zero.

```lua
AddPedStayOutVolume(ped: Ped, volumeId: integer): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `volumeId` (integer): Handle of an existing spatial volume.

## Returns

Zero on this version, including after registering a volume.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AddPedStayOutVolume(PlayerPedId(), 0))
```

See also: RemovePedStayOutVolume
