---
name: SetIncidentResponseFlags
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetIncidentResponseFlags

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetIncidentResponseFlags(0, 0, true, true)
```
