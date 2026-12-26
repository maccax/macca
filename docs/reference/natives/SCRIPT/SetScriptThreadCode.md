---
name: SetScriptThreadCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptThreadCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
