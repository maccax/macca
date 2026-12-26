---
name: RequestPerscharSpawnTask
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestPerscharSpawnTask

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a persistent character spawn and returns a task reference to track.

```lua
RequestPerscharSpawnTask(perschar: Entity, taskRequest: int64, taskToken: integer): int64
```

## Parameters

- `perschar` (Entity): Live persistent character handle.
- `taskRequest` (int64): Managed task request reference. Keep the engine-issued value.
- `taskToken` (integer): Token supplied by the task manager.

## Returns

Requests a persistent character spawn and returns a task reference to track.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestPerscharSpawnTask(perschar, taskRequest, taskToken)
```
