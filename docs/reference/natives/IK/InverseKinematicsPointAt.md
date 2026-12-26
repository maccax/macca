---
name: InverseKinematicsPointAt
kind: native
category: IK
status: experimental
confidence: probable
---

# InverseKinematicsPointAt

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Directs the ped's pointing motion using an inverse-kinematics target description.

```lua
InverseKinematicsPointAt(ped: Ped, pointRequest: bytes[80]): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `pointRequest` (bytes[80]): Record with pointing settings and target.

## Returns

No return value.

See also: InverseKinematicsRequestLookAt, InverseKinematicsIsActive, InverseKinematicsSetDisabledForPed
