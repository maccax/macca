---
name: RemoveMotionTypeAsset
kind: native
category: PED
status: experimental
confidence: strong
---

# RemoveMotionTypeAsset

Releases a movement asset requested for the ped.

```lua
RemoveMotionTypeAsset(motionHash: Hash, ped: Ped): void
```

## Parameters

- `motionHash` (Hash): Identifier of the movement state or asset named by this operation.
- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only.

See also: HasMotionTypeAssetLoaded, RequestMotionTypeAsset
