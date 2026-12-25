---
name: SendEntityEventWithOptions
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SendEntityEventWithOptions

Sends a structured event to a dynamic entity with two extra settings.

```lua
SendEntityEventWithOptions(entity: Entity, eventData: bytes[48], optionA: integer, optionB: integer): void
```

## Parameters

- `entity` (Entity): Entity in the world.
- `eventData` (bytes[48]): Complete event record of the expected type.
- `optionA` (integer): First dispatch setting, 1 observed.
- `optionB` (integer): Second setting, 0 observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventData: complete event record of the expected type
-- optionA: first dispatch setting, 1 observed
-- optionB: second setting, 0 observed
SendEntityEventWithOptions(PlayerPedId(), eventData, optionA, optionB)
```
