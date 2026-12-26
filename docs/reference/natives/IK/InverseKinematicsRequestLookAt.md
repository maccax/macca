---
name: InverseKinematicsRequestLookAt
kind: native
category: IK
status: experimental
confidence: probable
---

# InverseKinematicsRequestLookAt

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the ped to look at the target described in an inverse-kinematics request.

```lua
InverseKinematicsRequestLookAt(ped: Ped, lookRequest: bytes[120]): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `lookRequest` (bytes[120]): Record with gaze settings and target.

## Returns

No return value.

See also: InverseKinematicsPointAt, InverseKinematicsIsActive, InverseKinematicsSetDisabledForPed
