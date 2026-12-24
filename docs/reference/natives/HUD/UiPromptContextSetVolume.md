---
name: UiPromptContextSetVolume
kind: native
category: HUD
status: stable
confidence: strong
---

# UiPromptContextSetVolume

Shows a prompt only inside a volume: a zone of the world (box, cylinder...), nothing to do with sound.

```lua
UiPromptContextSetVolume(prompt: integer, volumeId: integer): void
```

## Parameters

- `prompt` (integer): Prompt handle returned by UiPromptRegisterBegin.
- `volumeId` (integer): Handle of a world volume, as returned by CreateVolumeByHash.

## Returns

No return value.

## Notes

Client only, between UiPromptRegisterBegin and UiPromptRegisterEnd. A number that is not a volume does nothing. Seen in game on 21/12/2026: with a volume 200 m away, the prompt does not show; inside a volume, not tried yet.

## Example

```lua
-- a prompt that only shows within five metres of here
local zone = CreateVolumeByHash('volCylinder', GetEntityCoords(PlayerPedId()), vector3(0, 0, 0), vector3(5.0, 5.0, 3.0))
local prompt = UiPromptRegisterBegin()
UiPromptSetControlAction(prompt, 'input_context_a')
UiPromptSetLiteralText(prompt, 'Open')
UiPromptContextSetVolume(prompt, zone)
UiPromptSetStandardMode(prompt, 0)
UiPromptRegisterEnd(prompt)
```

See also: UiPromptContextSetEntity, UiPromptContextSetRadius
