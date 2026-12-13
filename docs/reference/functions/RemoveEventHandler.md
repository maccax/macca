---
name: RemoveEventHandler
kind: function
category: EVENT
status: stable
confidence: verified
---

# RemoveEventHandler

Unsubscribes the handler identified by a registration token.

```lua
RemoveEventHandler(handlerToken: EventHandler): void
```

## Parameters

- `handlerToken` (EventHandler): Registration token returned by AddEventHandler or RegisterNetEvent.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
local h = AddEventHandler("example:ready", function() end)
RemoveEventHandler(h)
```

See also: AddEventHandler, TriggerEvent
