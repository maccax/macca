---
name: RemovePedStayOutVolume
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RemovePedStayOutVolume(PlayerPedId(), 0))
```

See also: AddPedStayOutVolume
