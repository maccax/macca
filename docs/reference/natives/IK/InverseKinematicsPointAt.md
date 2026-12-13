---
name: InverseKinematicsPointAt
kind: native
category: IK
status: experimental
confidence: guess
---

# InverseKinematicsPointAt

Directs the ped's pointing motion using an inverse-kinematics target description.

```lua
InverseKinematicsPointAt(ped: Ped, pointRequest: IK request input): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `pointRequest` (IK request input): Prepared target and movement settings for this IK request. A supported request constructor is needed.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: InverseKinematicsRequestLookAt, InverseKinematicsIsActive, InverseKinematicsSetDisabledForPed
