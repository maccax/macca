---
name: RequestMotionTypeAsset
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestMotionTypeAsset

Requests a movement asset for the ped.

```lua
RequestMotionTypeAsset(motionHash: Hash, ped: Ped): void
```

## Parameters

- `motionHash` (Hash): Identifier of the movement state or asset named by this operation.
- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only.

See also: HasMotionTypeAssetLoaded, RemoveMotionTypeAsset
