---
name: RequestThreadExit
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# RequestThreadExit

Asks the specified game script thread to exit.

```lua
RequestThreadExit(threadId: integer): void
```

## Parameters

- `threadId` (integer): ID of a game script thread returned by the thread iterator.

## Returns

No return value.

## Notes

Client only. The game can defer or ignore an exit request.

## Example

```lua
local function requestExit(ownedThreadId)
    if IsThreadActive(ownedThreadId) then RequestThreadExit(ownedThreadId) end
end
```

See also: TerminateThread, DoesScriptWithNameHashExist
