---
name: RequestMotionTypeAsset
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestMotionTypeAsset(motionHash, PlayerPedId())
```

See also: HasMotionTypeAssetLoaded, RemoveMotionTypeAsset
