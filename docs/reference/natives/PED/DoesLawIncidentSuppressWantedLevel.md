---
name: DoesLawIncidentSuppressWantedLevel
kind: native
category: PED
status: stable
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

True if the incident suppresses the player's reported wanted level.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesLawIncidentSuppressWantedLevel(PlayerPedId(), 0))
```
