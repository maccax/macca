---
name: RegisterServerEvent
kind: function
category: EVENT
status: stable
confidence: verified
---

# RegisterServerEvent

Declares an event as eligible for network delivery and optionally installs a handler. Alias of RegisterNetEvent.

```lua
RegisterServerEvent(eventName: string, handler: function?): EventHandler?
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `handler` (function?): Lua function to run when the operation is dispatched.

## Returns

Handler token when a callback is supplied. Without a callback there are no return values.

## Notes

Server only.

## Example

```lua
RegisterServerEvent("example:ready", function(value) print(value) end)
```

See also: RegisterNetEvent
