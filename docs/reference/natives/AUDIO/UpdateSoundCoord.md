---
name: UpdateSoundCoord
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# UpdateSoundCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Moves an existing sound source to the specified coordinates.

```lua
UpdateSoundCoord(soundId: integer, position: vector3): void
```

## Parameters

- `soundId` (integer): Existing sound index from 0 to 99.
- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UpdateSoundCoord(soundId, position)
```
