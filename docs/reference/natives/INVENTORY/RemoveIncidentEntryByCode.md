---
name: RemoveIncidentEntryByCode
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# RemoveIncidentEntryByCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the first matching incident entry. Returns false if none matches.

```lua
RemoveIncidentEntryByCode(incidentId: integer, entryCode: integer): boolean
```

## Parameters

- `incidentId` (integer): Active incident ID.
- `entryCode` (integer): Nonzero incident entry key.

## Returns

Removes the first matching incident entry. Returns false if none matches.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveIncidentEntryByCode(incidentId, entryCode)
```
