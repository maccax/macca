---
name: RegisterNUICallback
kind: function
category: NUI
status: stable
confidence: verified
---

# RegisterNUICallback

Registers a function for requests from the resource's UI page.

```lua
RegisterNUICallback(callbackName: string, handler: function): EventHandler
```

## Parameters

- `callbackName` (string): Name of the callback used by the UI page.
- `handler` (function): Callback receiving the decoded request data and reply function. Call reply with the response.

## Returns

Handler token usable with RemoveEventHandler.

## Notes

Client only. When the page sends no body, the data is an empty table. The page may send up to 16 MB of text, not a file. It receives the whole answer, whatever its length, and gives up after 2 seconds (504).

## Example

```lua
RegisterNUICallback("close", function(data, reply)
    SetNuiFocus(false, false)
    reply({ ok = true })
end)
```

See also: RegisterNuiCallbackType, SendNUIMessage, SendNuiMessage
