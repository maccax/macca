---
name: CreatePedTask
kind: native
category: PED
status: experimental
confidence: strong
---

# CreatePedTask

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a ped creation task in the owning game script. The immediate result identifies the task. The completed task supplies the ped.

```lua
CreatePedTask(modelId: Model, position: vector3, heading: number, taskToken: uint32): int64
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).
- `position` (vector3): World-space position, in x, y, z order, in world units.
- `heading` (number): World heading in radians.
- `taskToken` (uint32): Owner token obtained for this task type in the active game script.

## Returns

64-bit ID of the creation task.

## Notes

Requires an active game script that owns this task type. Read the completed result on the owning script. The CreatePed helper instead takes a model name or hash and a heading in degrees.
