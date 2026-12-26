---
name: SetEntityAudioLevel
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetEntityAudioLevel

Applies a level to audio component for the entity and reports whether the operation was accepted.

```lua
SetEntityAudioLevel(entity: Entity, level: number, option: boolean): boolean
```

## Parameters

- `entity` (Entity): Existing world entity.
- `level` (number): Level from 0 to 1.
- `option` (boolean): Processing option, false observed.

## Returns

True if the entity's audio component accepted the level setting.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetEntityAudioLevel(PlayerPedId(), 1.0, true))
```
