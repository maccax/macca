---
name: ParsedDataFindFieldIndex
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# ParsedDataFindFieldIndex

Finds a field in parsed data for the selected record and writes its index on success.

```lua
ParsedDataFindFieldIndex(recordId: integer, fieldCode: integer, selector: integer): (boolean, integer)
```

## Parameters

- `recordId` (integer): Loaded data ID.
- `fieldCode` (integer): Code of the field whose index is needed.
- `selector` (integer): Additional lookup selector, scope unconfirmed.

## Returns

- `result` (boolean): result
- `fieldIndex` (integer): fieldIndex

## Notes

Experimental client call.
