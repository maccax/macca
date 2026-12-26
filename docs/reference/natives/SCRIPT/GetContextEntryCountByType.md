---
name: GetContextEntryCountByType
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetContextEntryCountByType

Returns the number of entries of the selected type in the context, or zero for a missing context or unknown type.

```lua
GetContextEntryCountByType(contextId: integer, entryType: integer): uint32
```

## Parameters

- `contextId` (integer): Identifier of the context to inspect.
- `entryType` (integer): Entry type from 0 to 16, types 1 and 2 observed.

## Returns

The context's entry count for that type, or 0 for a missing context or unknown type.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetContextEntryCountByType(0, 0))
```
