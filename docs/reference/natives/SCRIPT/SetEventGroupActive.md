---
name: SetEventGroupActive
kind: native
category: SCRIPT
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEventGroupActive(0, true)
```
