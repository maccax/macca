---
name: RemoveScriptEventType
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# RemoveScriptEventType

Removes a type from the current script's filter.

```lua
RemoveScriptEventType(group: integer, eventType: Hash): void
```

## Parameters

- `group` (integer): Queue group, 0 through 8.
- `eventType` (Hash): 32-bit event type selected for this group.

## Returns

No return value.

See also: AddScriptEventType
