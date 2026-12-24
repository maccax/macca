---
name: SetIkTarget
kind: native
category: PED
status: stable
confidence: strong
---

# SetIkTarget

Sets an inverse kinematics target for indices 1, 3 and 4. Only 3 and 4 use the supplied blend times in milliseconds.

```lua
SetIkTarget(ped: Ped, ikIndex: integer, entity: Entity, boneId: integer, offset: vector3, flags: integer, blendInMs: integer, blendOutMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `ikIndex` (integer): Inverse-kinematics effector index.
- `entity` (Entity): World entity used as the target or attachment reference.
- `boneId` (integer): Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton.
- `offset` (vector3): Translation in the local frame, in world distance units.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known.
- `blendInMs` (integer): Time to blend in the target, in milliseconds, time scale awaits confirmation.
- `blendOutMs` (integer): Time to blend out the target, in milliseconds, time scale awaits confirmation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' reaches for an object (3 and 4 take the two times)
local function reachFor(ped, object)
    SetIkTarget(ped, 3, object, 0, vector3(0.0, 0.0, 0.0), 0, 300, 300)
end
```

See also: DoesEntityExist, IsEntityAPed
