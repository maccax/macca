---
name: DatabindingNotifyArrayItemRemoved
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# DatabindingNotifyArrayItemRemoved

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reports removal of an item at a specific array index.

```lua
DatabindingNotifyArrayItemRemoved(bindingValue: int64, entryIndex: integer): void
```

## Parameters

- `bindingValue` (int64): Managed reference to the bound array field.
- `entryIndex` (integer): Item index within the bound array.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingValue: managed reference to the bound array field
-- entryIndex: item index within the bound array
DatabindingNotifyArrayItemRemoved(bindingValue, entryIndex)
```
