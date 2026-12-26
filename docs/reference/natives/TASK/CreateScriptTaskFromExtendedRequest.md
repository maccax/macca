---
name: CreateScriptTaskFromExtendedRequest
kind: native
category: TASK
status: experimental
confidence: strong
---

# CreateScriptTaskFromExtendedRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a game-script task from a 144-byte request, its context and the program's task token. The result identifies the task.

```lua
CreateScriptTaskFromExtendedRequest(requestData: bytes[144], context: int64, taskToken: uint32): int64
```

## Parameters

- `requestData` (bytes[144]): Request record produced for this task type. Its fields must already be initialized.
- `context` (int64): Context belonging to the request.
- `taskToken` (uint32): Token issued by the game program for this task type.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.
