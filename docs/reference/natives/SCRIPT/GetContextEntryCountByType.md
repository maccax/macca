---
name: GetContextEntryCountByType
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetContextEntryCountByType

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the number of entries of the selected type in the context, or zero for a missing context or unknown type.

```lua
GetContextEntryCountByType(contextId: integer, entryType: integer): uint32
```

## Parameters

- `contextId` (integer): Identifier of the context to inspect.
- `entryType` (integer): Entry type from 0 to 16, types 1 and 2 observed.

## Returns

Returns the number of entries of the selected type in the context, or zero for a missing context or unknown type.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- contextId: identifier of the context to inspect
-- entryType: entry type from 0 to 16, types 1 and 2 observed
print(GetContextEntryCountByType(contextId, entryType))
```
