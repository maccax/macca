---
name: HasIncidentEntryByCode
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# HasIncidentEntryByCode

Checks for an incident entry by code. Zero and a missing incident return false.

```lua
HasIncidentEntryByCode(incidentId: integer, entryCode: integer): boolean
```

## Parameters

- `incidentId` (integer): Active incident ID.
- `entryCode` (integer): Nonzero incident entry key.

## Returns

Checks for an incident entry by code. Zero and a missing incident return false.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- entryCode: the key of an entry, never 0.
local incident = GetPedIncidentId(PlayerPedId(), entryCode)
print(HasIncidentEntryByCode(incident, entryCode))
```
