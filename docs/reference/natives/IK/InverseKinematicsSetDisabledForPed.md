---
name: InverseKinematicsSetDisabledForPed
kind: native
category: IK
status: stable
confidence: strong
---

# InverseKinematicsSetDisabledForPed

Disables or re-enables a group of inverse-kinematics solvers on the ped.

```lua
InverseKinematicsSetDisabledForPed(ped: Ped, disableChannel: integer, disabled: boolean): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `disableChannel` (integer): IK group selector, 0-8. Some selectors affect multiple solvers.
- `disabled` (boolean): True disables the selected group, false re-enables it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
InverseKinematicsSetDisabledForPed(PlayerPedId(), 0, true)
```

See also: InverseKinematicsRequestLookAt, InverseKinematicsPointAt, InverseKinematicsIsActive
