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
- `motionHash` (Hash): Way of moving, by its name or its hash: [walk-styles.md](../../walk-styles.md) has the 109 of them, for example "casual", "generic_med_drunk" (drunk), "injured_left_leg" (limping), "arrested", "pushing_vehicle", "stealth" or "heavy". One the model does not have never loads.

## Returns

No return value.

## Notes

Client only. Load the way of moving first (RequestMotionTypeAsset). On the player or on a ped created by a script, the other players see it too; such a ped keeps it when another player takes it over.

## Example

```lua
local ped = PlayerPedId()
RequestMotionTypeAsset("generic_med_drunk", ped)
while not HasMotionTypeAssetLoaded("generic_med_drunk", ped) do Wait(0) end
SetPedDesiredLocoMotionType(ped, "generic_med_drunk")
```

See also: RequestMotionTypeAsset, HasMotionTypeAssetLoaded, ClearPedDesiredLocoMotionType, SetPedMaxMoveBlendRatio
