---
name: SetPedActivateWoundEffect
kind: native
category: PED
status: stable
confidence: probable
---

# SetPedActivateWoundEffect

Configures a wound effect for the ped.

```lua
SetPedActivateWoundEffect(ped: Ped, woundType: integer, boneId: integer, woundVectorA: vector3, woundVectorB: vector3, intensity: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `woundType` (integer): Selector for the wound effect.
- `boneId` (integer): Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton.
- `woundVectorA` (vector3): Additional wound vector a parameter. Its interpretation and accepted range are not confirmed yet.
- `woundVectorB` (vector3): Additional wound vector b parameter. Its interpretation and accepted range are not confirmed yet.
- `intensity` (number): Wound-effect strength from 0 to 1 inclusive.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local function wound(ped, woundType)
    SetPedActivateWoundEffect(ped, woundType, 21030, vector3(0.0, 0.0, 0.0), vector3(0.0, 0.0, 0.0), 1.0)
end
```

See also: UpdatePedWoundEffect
