---
name: InverseKinematicsIsActive
kind: native
category: IK
status: experimental
confidence: strong
---

# InverseKinematicsIsActive

Checks if the selected inverse-kinematics channel is active on a ped. Unsupported selectors return false.

```lua
InverseKinematicsIsActive(ped: Ped, queryChannel: integer): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `queryChannel` (integer): IK group selector, 0 to 6. Each selects one or two internal solvers. Limb names are unconfirmed.

## Returns

True if any solver associated with the selector is active.

## Notes

Client only.

See also: InverseKinematicsRequestLookAt, InverseKinematicsPointAt, InverseKinematicsSetDisabledForPed
