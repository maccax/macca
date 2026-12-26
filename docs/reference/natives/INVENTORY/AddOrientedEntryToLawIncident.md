---
name: AddOrientedEntryToLawIncident
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# AddOrientedEntryToLawIncident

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

True if the entry was added to the player's incident, false for a zero direction.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local me = PlayerPedId()
print(AddOrientedEntryToLawIncident(GetEntityCoords(me), GetEntityForwardVector(me), reportKey, me, 0, false))
```
