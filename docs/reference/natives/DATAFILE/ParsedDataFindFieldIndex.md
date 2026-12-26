---
name: ParsedDataFindFieldIndex
kind: native
category: DATAFILE
status: stable
confidence: strong
---

# ParsedDataFindFieldIndex

Finds a field in the parsed data of a record and returns its index.

```lua
ParsedDataFindFieldIndex(recordId: integer, fieldCode: integer, selector: integer): (boolean, integer)
```

## Parameters

- `recordId` (integer): Loaded data ID.
- `fieldCode` (integer): Code of the field whose index is needed.
- `selector` (integer): Additional lookup selector, scope not confirmed yet.

## Returns

- `found` (boolean): True when the game found it.
- `fieldIndex` (integer): The index of the field.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, fieldIndex = ParsedDataFindFieldIndex(0, 0, 0)
print(found, fieldIndex)
```
