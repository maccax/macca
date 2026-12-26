---
name: AddOrientedEntryToLawIncident
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# AddOrientedEntryToLawIncident

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds an entry with a position, direction and key to the player's law incident. Rejects a zero direction.

```lua
AddOrientedEntryToLawIncident(reportPosition: vector3, reportDirection: vector3, reportKey: Hash, playerPed: Ped, incidentKey: integer, reportOption: boolean): boolean
```

## Parameters

- `reportPosition` (vector3): Nonzero position proposed for the incident.
- `reportDirection` (vector3): Nonzero direction. The engine normalizes it.
- `reportKey` (Hash): Definition key recognized by the incident manager.
- `playerPed` (Ped): Player character to check or change.
- `incidentKey` (integer): Player incident key. Zero uses the current selection.
- `reportOption` (boolean): Option for the stored entry, effect not confirmed yet.

## Returns

Adds an entry with a position, direction and key to the player's law incident. Rejects a zero direction.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddOrientedEntryToLawIncident(reportPosition, reportDirection, reportKey, playerPed, incidentKey, reportOption)
```
