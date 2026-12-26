---
name: DatabindingNotifyArrayItemInserted
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# DatabindingNotifyArrayItemInserted

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reports an insertion at the given index. A negative index selects the append notification.

```lua
DatabindingNotifyArrayItemInserted(bindingValue: int64, entryIndex: integer): void
```

## Parameters

- `bindingValue` (int64): Managed reference to the bound array field.
- `entryIndex` (integer): Insertion index or -1 for the end.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingValue: managed reference to the bound array field
-- entryIndex: insertion index or -1 for the end
DatabindingNotifyArrayItemInserted(bindingValue, entryIndex)
```
