---
name: Unnamed_14919
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# Unnamed_14919

Creates a game-script task for a parsed-data entry and returns the task identifier.

```lua
Unnamed_14919(entryId: integer, context: int64, taskToken: integer): int64
```

## Parameters

- `entryId` (integer): Identifier of the entry to release.
- `context` (int64): Context belonging to the request. Observed: 32693.
- `taskToken` (integer): Token issued by the game program for this task type. Observed: 32693.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.

Nobody knows its real name yet: `Unnamed_14919` is a placeholder. An idea? Open an issue.
