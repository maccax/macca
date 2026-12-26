---
name: RemoveGroupParameter
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# RemoveGroupParameter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the keyed parameter from its group and may also discard the group when empty.

```lua
RemoveGroupParameter(groupCode: uint32, entryCode: uint32): void
```

## Parameters

- `groupCode` (uint32): Code used to identify the group.
- `entryCode` (uint32): Key of the entry in the selected collection.

## Returns

No return value.

## Notes

Experimental client call.
