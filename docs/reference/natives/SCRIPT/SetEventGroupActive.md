---
name: SetEventGroupActive
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetEventGroupActive

Requests activation or deactivation of an event group.

```lua
SetEventGroupActive(groupId: integer, enabled: boolean): void
```

## Parameters

- `groupId` (integer): Event group identifier.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
SetEventGroupActive(groupId, true)
```
