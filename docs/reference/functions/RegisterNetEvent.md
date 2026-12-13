---
name: RegisterNetEvent
kind: function
category: EVENT
status: stable
confidence: verified
---

# RegisterNetEvent

Declares an event as eligible for network delivery and optionally installs a handler.

```lua
RegisterNetEvent(eventName: string, handler: function?): EventHandler?
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `handler` (function?): Lua function to run when the operation is dispatched.

## Returns

Handler token when a callback is supplied. Without a callback there are no return values.

## Notes

Client and server.

## Example

```lua
RegisterNetEvent("example:ready", function(value) print(value) end)
```

See also: AddEventHandler
