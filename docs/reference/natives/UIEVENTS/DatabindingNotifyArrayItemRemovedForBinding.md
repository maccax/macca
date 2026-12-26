---
name: DatabindingNotifyArrayItemRemovedForBinding
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# DatabindingNotifyArrayItemRemovedForBinding

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Notifies a binding that an item was removed at the specified position.

```lua
DatabindingNotifyArrayItemRemovedForBinding(bindingCode: uint32, bindingValue: int64, entryIndex: integer): void
```

## Parameters

- `bindingCode` (uint32): Binding code receiving the notification.
- `bindingValue` (int64): Managed reference to the bound array field.
- `entryIndex` (integer): Item index within the bound array.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingCode: binding code receiving the notification
-- bindingValue: managed reference to the bound array field
-- entryIndex: item index within the bound array
DatabindingNotifyArrayItemRemovedForBinding(bindingCode, bindingValue, entryIndex)
```
