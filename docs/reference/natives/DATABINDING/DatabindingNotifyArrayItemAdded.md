---
name: DatabindingNotifyArrayItemAdded
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingNotifyArrayItemAdded

Notifies the interface that an item was appended to a bound array.

```lua
DatabindingNotifyArrayItemAdded(bindingValue: int64): void
```

## Parameters

- `bindingValue` (int64): Managed reference to the bound array field.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingValue: managed reference to the bound array field
DatabindingNotifyArrayItemAdded(bindingValue)
```
