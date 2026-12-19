---
name: RemoveScriptEventType
kind: native
category: SCRIPT
status: stable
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

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveScriptEventType(0, eventType)
```

See also: AddScriptEventType
