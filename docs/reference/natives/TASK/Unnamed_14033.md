---
name: Unnamed_14033
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_14033

Builds a game-script task from a 144-byte request, its context and the program’s task token. The result identifies the task.

```lua
Unnamed_14033(requestData: bytes[144], context: int64, taskToken: uint32): int64
```

## Parameters

- `requestData` (bytes[144]): Request record produced for this task type. Its fields must already be initialized.
- `context` (int64): Context belonging to the request.
- `taskToken` (uint32): Token issued by the game program for this task type. Observed: 30386, 31543, 36620.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.

Nobody knows its real name yet: `Unnamed_14033` is a placeholder. An idea? Open an issue.
