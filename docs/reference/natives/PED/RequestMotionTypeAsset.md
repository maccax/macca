---
name: RequestMotionTypeAsset
kind: native
category: PED
status: stable
confidence: strong
---

# RequestMotionTypeAsset

Loads a way of moving for a ped, before SetPedDesiredLocoMotionType.

```lua
RequestMotionTypeAsset(motionHash: Hash, ped: Ped): void
```

## Parameters

- `motionHash` (Hash): Way of moving, by its name or its hash: "normal", "casual", "jogger", "brave", "heavy", "agitated", "nervous", "angry", "furious", "scared", "panic", "dazed", "on_fire", "stealth", "combat" or "downed" (wounded on the ground). One the model does not have never loads.
- `ped` (Ped): Handle of the target ped.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestMotionTypeAsset("dazed", PlayerPedId())
```

See also: HasMotionTypeAssetLoaded, SetPedDesiredLocoMotionType, RemoveMotionTypeAsset
