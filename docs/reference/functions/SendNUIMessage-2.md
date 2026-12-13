---
name: SendNUIMessage
kind: function
category: NUI
status: stable
confidence: verified
---

# SendNUIMessage

Encodes a Lua value to JSON and delivers it to the resource's UI page.

```lua
SendNUIMessage(message: any): void
```

## Parameters

- `message` (any): JSON-encodable Lua value for the UI page.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SendNUIMessage({ visible = true, hour = GetClockHours() })
```

See also: RegisterNUICallback, RegisterNuiCallbackType, SendNuiMessage
