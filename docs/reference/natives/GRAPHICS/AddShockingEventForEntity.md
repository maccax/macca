---
name: AddShockingEventForEntity
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AddShockingEventForEntity

Creates a shocking event tied to an entity and returns its ID or zero on failure.

```lua
AddShockingEventForEntity(eventType: integer, entity: Entity, duration: number, effectA: number, effectB: number, effectC: number, effectD: number, effectE: number, effectF: number, offset: vector3, effectG: number, eventValue: number, eventFlag: boolean, optionA: integer = 0, optionB: integer = 0): integer
```

## Parameters

- `eventType` (integer): Event type number.
- `entity` (Entity): Source entity.
- `duration` (number): Likely duration, unit unknown.
- `effectA` (number): Response setting. Its exact role is unknown.
- `effectB` (number): Response setting. Its exact role is unknown.
- `effectC` (number): Response setting. Its exact role is unknown.
- `effectD` (number): Response setting. Its exact role is unknown.
- `effectE` (number): Response setting. Its exact role is unknown.
- `effectF` (number): Response setting. Its exact role is unknown.
- `offset` (vector3): Vector added to the position.
- `effectG` (number): Response setting. Its exact role is unknown.
- `eventValue` (number): Setting passed to the event.
- `eventFlag` (boolean): Option whose effect is still unknown.
- `optionA` (integer): Option whose effect is still unknown.
- `optionB` (integer): Option whose effect is still unknown.

## Returns

Creates a shocking event tied to an entity and returns its ID or zero on failure.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function shock(eventType, entity)
    return AddShockingEventForEntity(eventType, entity, 10.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, vector3(0.0, 0.0, 0.0), 1.0, 1.0, true)
end
```
