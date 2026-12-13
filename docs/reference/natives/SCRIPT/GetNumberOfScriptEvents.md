---
name: GetNumberOfScriptEvents
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# GetNumberOfScriptEvents

Builds the filtered selection for the current script and returns its length.

```lua
GetNumberOfScriptEvents(group: integer): integer
```

## Parameters

- `group` (integer): Queue group, 0 through 8.

## Returns

Selected entries. An empty filter returns zero.

## Notes

Counting another group replaces this selection.

See also: ReadScriptEventTypes, ReadScriptEventData
