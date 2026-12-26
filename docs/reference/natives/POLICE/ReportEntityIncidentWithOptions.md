---
name: ReportEntityIncidentWithOptions
kind: native
category: POLICE
status: stable
confidence: strong
---

# ReportEntityIncidentWithOptions

Builds an incident record linking an entity, a ped, a key and several reporting options.

```lua
ReportEntityIncidentWithOptions(entity: Entity, incidentKey: integer, relatedPed: Entity, category: integer, optionA: boolean, optionB: boolean, weight: number, optionC: boolean = false): void
```

## Parameters

- `entity` (Entity): Entity whose component or state is accessed.
- `incidentKey` (integer): 32-bit integer. Which values are valid is not known yet.
- `relatedPed` (Entity): Current world entity handle.
- `category` (integer): 32-bit integer. Which values are valid is not known yet.
- `optionA` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `optionB` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `weight` (number): Single-precision value. Units and limits are not known yet.
- `optionC` (boolean): Switch accepting false or true. What it does on its own is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function report(entity, incident, ped)
    ReportEntityIncidentWithOptions(entity, incident, ped, 0, true, true, 1.0)
end
```
