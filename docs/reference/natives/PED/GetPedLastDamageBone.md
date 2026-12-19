---
name: GetPedLastDamageBone
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedLastDamageBone

Finds the last damaged bone. Check the result before using the bone ID.

```lua
GetPedLastDamageBone(ped: Ped): (boolean, Hash)
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

- `found` (boolean): True if the lookup succeeds. Read the separate output only for a successful lookup.
- `outBone` (Hash): Bone ID, valid on success.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outBone = GetPedLastDamageBone(PlayerPedId())
print(found, outBone)
```

See also: GetPedBoneIndex, GetPedBoneCoords
