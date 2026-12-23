---
name: SetPedDesiredLocoMotionType
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDesiredLocoMotionType

Gives a ped another way of walking and running. It stays until ClearPedDesiredLocoMotionType.

```lua
SetPedDesiredLocoMotionType(ped: Ped, motionHash: Hash): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `motionHash` (Hash): Way of moving, by its name or its hash: "normal", "casual", "jogger", "brave", "heavy", "agitated", "nervous", "angry", "furious", "scared", "panic", "dazed", "on_fire", "stealth", "combat" or "downed" (wounded on the ground). One the model does not have never loads.

## Returns

No return value.

## Notes

Client only. Load the way of moving first (RequestMotionTypeAsset). On the player or on a ped created by a script, the other players see it too; such a ped keeps it when another player takes it over.

## Example

```lua
local ped = PlayerPedId()
RequestMotionTypeAsset("dazed", ped)
while not HasMotionTypeAssetLoaded("dazed", ped) do Wait(0) end
SetPedDesiredLocoMotionType(ped, "dazed")
```

See also: RequestMotionTypeAsset, HasMotionTypeAssetLoaded, ClearPedDesiredLocoMotionType, SetPedMaxMoveBlendRatio
