---
name: GetNumberOfScriptEvents
kind: native
category: SCRIPT
status: stable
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

Client only. Counting another group replaces this selection. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumberOfScriptEvents(0))
```

See also: ReadScriptEventTypes, ReadScriptEventData
