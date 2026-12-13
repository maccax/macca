---
name: TerminateThread
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# TerminateThread

Terminates the specified game script thread.

```lua
TerminateThread(threadId: integer): void
```

## Parameters

- `threadId` (integer): ID of a game script thread returned by the thread iterator.

## Returns

No return value.

## Notes

Client only. ID 0 leaves running threads alone. Use the ID of a thread owned by your script when terminating work.

## Example

```lua
local function stopOwnedThread(ownedThreadId)
    TerminateThread(ownedThreadId)
end
```

See also: GetIdOfThisThread, RequestThreadExit
