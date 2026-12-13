---
name: SetPedActivateWoundEffect
kind: native
category: PED
status: experimental
confidence: guess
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
- `woundVectorA` (vector3): Additional wound vector a parameter. Its interpretation and accepted range remain unconfirmed.
- `woundVectorB` (vector3): Additional wound vector b parameter. Its interpretation and accepted range remain unconfirmed.
- `intensity` (number): Wound-effect strength from 0 to 1 inclusive.

## Returns

No return value.

## Notes

Experimental.

See also: UpdatePedWoundEffect
