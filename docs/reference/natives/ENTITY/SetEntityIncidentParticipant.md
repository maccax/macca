---
name: SetEntityIncidentParticipant
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityIncidentParticipant

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- firstEntity: entity associated with the incident
-- selector: operation selector, exact meaning unconfirmed
-- secondEntity: entity to link to the incident
SetEntityIncidentParticipant(firstEntity, selector, secondEntity)
```
