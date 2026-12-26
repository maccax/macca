---
name: CreatePedTaskWithOptions
kind: native
category: TASK
status: experimental
confidence: strong
---

# CreatePedTaskWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a ped creation task with extra options and returns its identifier.

```lua
CreatePedTaskWithOptions(modelId: Model, position: vector3, heading: number, creationOptionA: boolean, creationOptionB: boolean, creationOptionC: boolean, extraData: int64, extraCode: integer, creationOptionD: boolean, context: bytes[16], taskToken: uint32): int64
```

## Parameters

- `modelId` (Model): Long identifier of the model to create.
- `position` (vector3): Spawn position for the ped.
- `heading` (number): Initial heading, unit not confirmed yet.
- `creationOptionA` (boolean): Separate creation option, effect not confirmed yet.
- `creationOptionB` (boolean): Separate creation option, effect not confirmed yet.
- `creationOptionC` (boolean): Separate creation option, effect not confirmed yet.
- `extraData` (int64): Long part of the additional descriptor.
- `extraCode` (integer): Final word of the additional descriptor.
- `creationOptionD` (boolean): Separate creation option, effect not confirmed yet.
- `context` (bytes[16]): Creation context copied as sixteen bytes.
- `taskToken` (uint32): Program token for this task.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.
