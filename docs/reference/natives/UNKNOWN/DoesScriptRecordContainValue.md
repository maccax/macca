---
name: DoesScriptRecordContainValue
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# DoesScriptRecordContainValue

Searches a record's list of 32-bit values for a match.

```lua
DoesScriptRecordContainValue(recordId: integer, value: integer): boolean
```

## Parameters

- `recordId` (integer): Identifier used to locate the record.
- `value` (integer): 32-bit integer. Which values are valid is not known yet.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesScriptRecordContainValue(0, 0))
```
