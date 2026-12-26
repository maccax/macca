---
name: SetEntityAudioLevel
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SetEntityAudioLevel

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a level to audio component for the entity and reports whether the operation was accepted.

```lua
SetEntityAudioLevel(entity: Entity, level: number, option: boolean): boolean
```

## Parameters

- `entity` (Entity): Existing world entity.
- `level` (number): Level from 0 to 1.
- `option` (boolean): Processing option, false observed.

## Returns

Applies a level to audio component for the entity and reports whether the operation was accepted.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(SetEntityAudioLevel(PlayerPedId(), 1.0, true))
```
