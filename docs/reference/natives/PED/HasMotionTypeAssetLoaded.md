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

- `motionHash` (Hash): Way of moving, by its name or its hash: "normal", "casual", "jogger", "brave", "heavy", "agitated", "nervous", "angry", "furious", "scared", "panic", "dazed", "on_fire", "stealth", "combat" or "downed" (wounded on the ground). One the model does not have never loads.
- `ped` (Ped): Handle of the target ped.

## Returns

true if a movement asset is loaded for the ped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasMotionTypeAssetLoaded("dazed", PlayerPedId()))
```

See also: RemoveMotionTypeAsset, RequestMotionTypeAsset
