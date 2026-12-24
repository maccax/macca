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
- `incidentKey` (integer): 32-bit integer. The valid domain is unresolved.
- `relatedPed` (Entity): Current world entity handle.
- `category` (integer): 32-bit integer. The valid domain is unresolved.
- `optionA` (boolean): Switch accepting false or true. Its individual effect is unresolved.
- `optionB` (boolean): Switch accepting false or true. Its individual effect is unresolved.
- `weight` (number): Single-precision value. Units and limits are unresolved.
- `optionC` (boolean): Switch accepting false or true. Its individual effect is unresolved.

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
