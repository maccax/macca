---
name: RemoveIncidentEntryByCode
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# RemoveIncidentEntryByCode

Removes the first matching incident entry. Returns false if none matches.

```lua
RemoveIncidentEntryByCode(incidentId: integer, entryCode: integer): boolean
```

## Parameters

- `incidentId` (integer): Active incident ID.
- `entryCode` (integer): Nonzero incident entry key.

## Returns

True if the first matching incident entry was removed, false if none matched.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RemoveIncidentEntryByCode(0, 0))
```
