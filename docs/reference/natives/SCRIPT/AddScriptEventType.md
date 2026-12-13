---
name: AddScriptEventType
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# AddScriptEventType

Adds a type to the current script's filter for the group. Repeated registration keeps one entry.

```lua
AddScriptEventType(group: integer, eventType: Hash): void
```

## Parameters

- `group` (integer): Queue group, 0 through 8.
- `eventType` (Hash): 32-bit event type selected for this group.

## Returns

No return value.

See also: RemoveScriptEventType, GetNumberOfScriptEvents
