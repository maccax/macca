---
name: DatabindingNotifyArrayClearedForBinding
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# DatabindingNotifyArrayClearedForBinding

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Notifies a binding that its array has been cleared.

```lua
DatabindingNotifyArrayClearedForBinding(bindingCode: uint32, bindingValue: int64): void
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
DatabindingNotifyArrayClearedForBinding(bindingCode, bindingValue)
```
