---
name: Macca.CreateThread
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.CreateThread

Schedules a resource coroutine which may yield through Wait. Alias of CreateThread.

```lua
Macca.CreateThread(handler: function): integer
```

## Parameters

- `handler` (function): Lua function to run when the operation is dispatched.

## Returns

Resource thread identifier.

## Notes

Client and server.

## Example

```lua
local id = Macca.CreateThread(function()
    Wait(0)
    print(GetGameTimer())
end)
```

See also: CreateThread
