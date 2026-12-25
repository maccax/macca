---
name: SetScriptThreadCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptThreadCode

Changes the code associated with the resolved thread and updates its registration.

```lua
SetScriptThreadCode(threadId: integer, threadCode: integer): void
```

## Parameters

- `threadId` (integer): Target thread identifier.
- `threadCode` (integer): Code associated with this thread.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- threadId: target thread identifier
-- threadCode: code associated with this thread
SetScriptThreadCode(threadId, threadCode)
```
