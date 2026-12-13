---
name: RegisterNuiCallbackType
kind: function
category: NUI
status: stable
confidence: verified
---

# RegisterNuiCallbackType

Accepts a callback type name. Use RegisterNUICallback to install its handler.

```lua
RegisterNuiCallbackType(callbackName: string): void
```

## Parameters

- `callbackName` (string): Name of the callback used by the UI page.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
RegisterNuiCallbackType("close")
```

See also: RegisterNUICallback, SendNUIMessage, SendNuiMessage
