---
name: SendNuiMessage
kind: function
category: NUI
status: stable
confidence: verified
---

# SendNuiMessage

Sends a JSON string to the resource's UI page.

```lua
SendNuiMessage(jsonText: string): void
```

## Parameters

- `jsonText` (string): Serialized JSON for the UI page.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SendNuiMessage('{"visible":true}')
```

See also: RegisterNUICallback, RegisterNuiCallbackType, SendNUIMessage
