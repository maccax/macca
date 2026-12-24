---
name: SetEntityIncidentPed
kind: native
category: POLICE
status: stable
confidence: strong
---

# SetEntityIncidentPed

Updates a record associated with an entity, a key and a ped. Calls associated with a law incident supply the player ped as the third argument.

```lua
SetEntityIncidentPed(entity: Entity, incidentKey: integer, ped: Ped): void
```

## Parameters

- `entity` (Entity): Entity linked to the report.
- `incidentKey` (integer): Key of the incident to update.
- `ped` (Ped): Ped to associate with the record. A null handle is handled.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function linkIncident(entity, incident)
    SetEntityIncidentPed(entity, incident, PlayerPedId())
end
```

See also: ClearPlayerWantedLevel
