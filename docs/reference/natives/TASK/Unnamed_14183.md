---
name: Unnamed_14183
kind: native
category: TASK
status: experimental
confidence: strong
---

# Unnamed_14183

Builds a game-script task from a 48-byte request, context and program token.

```lua
Unnamed_14183(requestData: bytes[48], context: int64, taskToken: integer): int64
```

## Parameters

- `requestData` (bytes[48]): Request record produced for this task type. Its fields must already be initialized.
- `context` (int64): Context belonging to the request.
- `taskToken` (integer): Token issued by the game program for this task type. Observed: 43802.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.

Nobody knows its real name yet: `Unnamed_14183` is a placeholder. An idea? Open an issue.
