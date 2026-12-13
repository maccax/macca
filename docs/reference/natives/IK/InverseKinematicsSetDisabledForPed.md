---
name: InverseKinematicsSetDisabledForPed
kind: native
category: IK
status: experimental
confidence: strong
---

# InverseKinematicsSetDisabledForPed

Disables or re-enables a group of inverse-kinematics solvers on the ped.

```lua
InverseKinematicsSetDisabledForPed(ped: Ped, disableChannel: integer, disabled: boolean): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `disableChannel` (integer): IK group selector, 0 to 8. Some selectors affect multiple solvers.
- `disabled` (boolean): True disables the selected group, false re-enables it.

## Returns

No return value.

## Notes

Client only.

See also: InverseKinematicsRequestLookAt, InverseKinematicsPointAt, InverseKinematicsIsActive
