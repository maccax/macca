---
name: DatabindingNotifyArrayItemAddedForBinding
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# DatabindingNotifyArrayItemAddedForBinding

Notifies the specified binding that an item was appended.

```lua
DatabindingNotifyArrayItemAddedForBinding(bindingCode: uint32, bindingValue: int64): void
```

## Parameters

- `bindingCode` (uint32): Binding code receiving the notification.
- `bindingValue` (int64): Managed reference to the bound array field.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingCode: binding code receiving the notification
-- bindingValue: managed reference to the bound array field
DatabindingNotifyArrayItemAddedForBinding(bindingCode, bindingValue)
```
