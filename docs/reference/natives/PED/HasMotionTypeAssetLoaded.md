---
name: HasMotionTypeAssetLoaded
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasMotionTypeAssetLoaded(motionHash, PlayerPedId()))
```

See also: RemoveMotionTypeAsset, RequestMotionTypeAsset
