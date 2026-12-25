---
name: DoesLawIncidentSuppressWantedLevel
kind: native
category: PED
status: experimental
confidence: strong
---

# DoesLawIncidentSuppressWantedLevel

Checks whether the selected incident suppresses the player's reported wanted level.

```lua
DoesLawIncidentSuppressWantedLevel(playerPed: Ped, incidentKey: integer): boolean
```

## Parameters

- `playerPed` (Ped): Local player ped.
- `incidentKey` (integer): Player incident key or 0 for the current incident.

## Returns

Checks whether the selected incident suppresses the player's reported wanted level.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- incidentKey: player incident key or 0 for the current incident
print(DoesLawIncidentSuppressWantedLevel(PlayerPedId(), incidentKey))
```
