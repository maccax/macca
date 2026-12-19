---
name: DeleteIncident
kind: native
category: MISC
status: stable
confidence: strong
---

# DeleteIncident

Releases the indicated incident.

```lua
DeleteIncident(incident: integer): void
```

## Parameters

- `incident` (integer): Identifier of an existing game incident.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DeleteIncident(0)
```
