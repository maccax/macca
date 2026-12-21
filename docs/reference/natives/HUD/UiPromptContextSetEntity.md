---
name: UiPromptContextSetEntity
kind: native
category: HUD
status: stable
confidence: verified
---

# UiPromptContextSetEntity

Shows a prompt only near an entity of the world: the hood of a car, a character to talk to.

```lua
UiPromptContextSetEntity(prompt: integer, entity: Entity): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `entity` (Entity): The vehicle, the character or the object that carries the prompt.

## Returns

No return value.

## Notes

Client only, between UiPromptRegisterBegin and UiPromptRegisterEnd, with UiPromptContextSetRadius. Seen in game on 21/12/2026: the context says from where the prompt shows. It appears at the bottom right of the screen, or in the world at this context with attribute 26 of UiPromptSetAttribute. About 2 m from the entity, a radius of 4 shows it and 0.5 hides it. UiPromptContextSetPoint then moves the point measured from, as an offset from the entity. For a zone, use UiPromptContextSetVolume.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId(), true)
if DoesEntityExist(car) then
    UiPromptContextSetEntity(prompt, car)
    UiPromptContextSetRadius(prompt, 2.5)
end
```

See also: UiPromptContextSetVolume, UiPromptContextSetPoint, UiPromptContextSetRadius
