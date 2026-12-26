---
name: DatabindingNotifyArrayItemPopped
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# DatabindingNotifyArrayItemPopped

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Notifies the interface that the last item was removed from a bound array.

```lua
DatabindingNotifyArrayItemPopped(bindingValue: int64): void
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
DatabindingNotifyArrayItemPopped(bindingValue)
```
