---
name: Macca.CreateThreadNow
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.CreateThreadNow

Starts a coroutine immediately and runs it until it yields or finishes.

```lua
Macca.CreateThreadNow(handler: function): boolean
```

## Parameters

- `handler` (function): Lua function to run when the operation is dispatched.

## Returns

true if the call suspended the coroutine.

## Notes

Client and server.

## Example

```lua
local suspended = Macca.CreateThreadNow(function() Wait(0) end)
print(suspended)
```

See also: CreateThread
