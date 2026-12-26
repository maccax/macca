---
name: CreateScriptTaskFromRequest
kind: native
category: TASK
status: experimental
confidence: strong
---

# CreateScriptTaskFromRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a task from a 48-byte request, a context and a token. Returns the task ID.

```lua
CreateScriptTaskFromRequest(requestData: bytes[48], context: int64, taskToken: integer = 43802): int64
```

## Parameters

- `requestData` (bytes[48]): Request record produced for this task type. Its fields must already be initialized.
- `context` (int64): 64-bit context reference for this request.
- `taskToken` (integer): Token for this task type. Its validity in other contexts is unknown.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.
