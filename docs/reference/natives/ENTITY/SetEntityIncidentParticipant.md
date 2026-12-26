---
name: SetEntityIncidentParticipant
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityIncidentParticipant

Links another entity to an incident under a selected role.

```lua
SetEntityIncidentParticipant(firstEntity: Entity, selector: integer, secondEntity: Entity): void
```

## Parameters

- `firstEntity` (Entity): Entity associated with the incident.
- `selector` (integer): Operation selector, exact meaning not confirmed yet.
- `secondEntity` (Entity): Entity to link to the incident.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityIncidentParticipant(PlayerPedId(), 0, PlayerPedId())
```
