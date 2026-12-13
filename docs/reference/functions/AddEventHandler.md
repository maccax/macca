---
name: AddEventHandler
kind: function
category: EVENT
status: stable
confidence: verified
---

# AddEventHandler

Subscribes a function to an event.

```lua
AddEventHandler(eventName: string, handler: function): EventHandler
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `handler` (function): Lua function to run when the operation is dispatched.

## Returns

A token with name and key for RemoveEventHandler.

## Notes

Client and server.

## Example

```lua
local h = AddEventHandler("example:ready", function(value) print(value) end)
TriggerEvent("example:ready", 1)
RemoveEventHandler(h)
```

See also: RemoveEventHandler, TriggerEvent
