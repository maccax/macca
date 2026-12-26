---
name: InverseKinematicsIsActive
kind: native
category: IK
status: stable
confidence: strong
---

# InverseKinematicsIsActive

Checks if the selected inverse-kinematics channel is active on a ped. Unsupported selectors return false.

```lua
InverseKinematicsIsActive(ped: Ped, queryChannel: integer): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `queryChannel` (integer): IK group selector, 0-6. Each selects one or two internal solvers. Limb names are not confirmed yet.

## Returns

True if any solver associated with the selector is active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(InverseKinematicsIsActive(PlayerPedId(), 0))
```

See also: InverseKinematicsRequestLookAt, InverseKinematicsPointAt, InverseKinematicsSetDisabledForPed
