---
name: HasMotionTypeAssetLoaded
kind: native
category: PED
status: experimental
confidence: strong
---

# HasMotionTypeAssetLoaded

Checks whether a movement asset is loaded for the ped.

```lua
HasMotionTypeAssetLoaded(motionHash: Hash, ped: Ped): boolean
```

## Parameters

- `motionHash` (Hash): Identifier of the movement state or asset named by this operation.
- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if a movement asset is loaded for the ped, otherwise false.

## Notes

Client only.

See also: RemoveMotionTypeAsset, RequestMotionTypeAsset
