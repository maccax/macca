---
name: GetPedLastDamageBone
kind: native
category: PED
status: experimental
confidence: guess
---

# GetPedLastDamageBone

Looks up the last damaged bone and writes its identifier on success.

```lua
GetPedLastDamageBone(ped: Ped, outBone: out<integer>): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `outBone` (out<integer>): Writable storage for the last damaged bone identifier.

## Returns

true if the lookup succeeds. Read the separate output only for a successful lookup.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetPedLastDamageBone.
```

See also: GetPedBoneIndex, GetPedBoneCoords
