---
name: DatabindingNotifyArrayItemPoppedForBinding
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# DatabindingNotifyArrayItemPoppedForBinding

Notifies a binding that its last array item was removed.

```lua
DatabindingNotifyArrayItemPoppedForBinding(bindingCode: uint32, bindingValue: int64): void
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
DatabindingNotifyArrayItemPoppedForBinding(bindingCode, bindingValue)
```
