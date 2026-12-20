---
name: PlaySoundFrontend
kind: function
category: AUDIO
status: stable
confidence: verified
---

# PlaySoundFrontend

Plays a menu sound.

```lua
PlaySoundFrontend(soundId: integer, name: string, set?: string): void
```

## Parameters

- `soundId` (integer): A number from GetSoundId.
- `name` (string): A sound: one of the game (ACCEPT, BACK, NAV_UP, NAV_DOWN, NAV_LEFT, NAV_RIGHT, NAV_ERROR) or a common name of the previous game (SELECT, BACK, CANCEL, ERROR, NAV_UP_DOWN).
- `set` (string): A sound set of the game; MAP_MENU_SOUNDSET by default.

## Returns

No return value.

## Notes

Client only. -1 as the number when you do not follow it. A name that is not in the set plays nothing. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
PlaySoundFrontend(-1, 'SELECT', 'HUD_FRONTEND_DEFAULT_SOUNDSET')
```

See also: GetSoundId, RequestSoundSet, CreateSound, PlaySound
