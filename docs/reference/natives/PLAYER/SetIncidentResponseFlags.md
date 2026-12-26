---
name: SetIncidentResponseFlags
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetIncidentResponseFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds or removes flags on an active incident response. Only the low eight bits are used.

```lua
SetIncidentResponseFlags(incidentId: integer, responseMask: uint32, enabled: boolean, bypassCheck: boolean): void
```

## Parameters

- `incidentId` (integer): Active incident ID.
- `responseMask` (uint32): Low eight bits of the mask, from 0 to 255.
- `enabled` (boolean): True to enable, false to disable.
- `bypassCheck` (boolean): True skips the first state check. Start with false.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetIncidentResponseFlags(incidentId, responseMask, enabled, bypassCheck)
```
