---
name: InverseKinematicsRequestLookAt
kind: native
category: IK
status: experimental
confidence: guess
---

# InverseKinematicsRequestLookAt

Asks the ped to look at the target described in an inverse-kinematics request.

```lua
InverseKinematicsRequestLookAt(ped: Ped, lookRequest: IK request input): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `lookRequest` (IK request input): Prepared target and movement settings for this IK request. A supported request constructor is needed.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: InverseKinematicsPointAt, InverseKinematicsIsActive, InverseKinematicsSetDisabledForPed
