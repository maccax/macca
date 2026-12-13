---
name: CreateThread
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# CreateThread

Schedules a resource coroutine which may yield through Wait.

```lua
CreateThread(handler: function): integer
```

## Parameters

- `handler` (function): Lua function to run when the operation is dispatched.

## Returns

Resource thread identifier.

## Notes

Client and server.

## Example

```lua
local id = CreateThread(function()
    Wait(0)
    print(GetGameTimer())
end)
```

See also: Wait, SetTimeout, ClearTimeout
