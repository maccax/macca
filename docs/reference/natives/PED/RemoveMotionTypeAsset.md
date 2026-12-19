---
name: RemoveMotionTypeAsset
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveMotionTypeAsset(motionHash, PlayerPedId())
```

See also: HasMotionTypeAssetLoaded, RequestMotionTypeAsset
