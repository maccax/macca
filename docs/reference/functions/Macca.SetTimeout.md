---
name: Macca.SetTimeout
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.SetTimeout

Schedules a callback after a delay. Alias of SetTimeout.

```lua
Macca.SetTimeout(milliseconds: number, handler: function): integer
```

## Parameters

- `milliseconds` (number): Delay in milliseconds. Zero yields or schedules at the next opportunity.
- `handler` (function): Lua function to run when the operation is dispatched.

## Returns

Timer handle that can be passed to ClearTimeout.

## Notes

Client and server.

## Example

```lua
local timer = Macca.SetTimeout(500, function() print("ready") end)
```

See also: SetTimeout
