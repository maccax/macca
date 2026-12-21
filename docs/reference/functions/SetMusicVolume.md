---
name: SetMusicVolume
kind: function
category: AUDIO
status: stable
confidence: verified
---

# SetMusicVolume

Lowers all the music of the game: race and mission music, radio and score. Sound effects and voices keep their volume, like with the music slider of the game's options.

```lua
SetMusicVolume(volume: number, fadeSeconds: number = 0): boolean
```

## Parameters

- `volume` (number): Decibels under the game's own music volume: 0 is the game's volume, -6 about half as loud, -99 or less silent. Above 0 counts as 0.
- `fadeSeconds` (number): Time to reach it, from 0 (at once) to 60.

## Returns

true. An error when the volume is not a number or the fade is negative.

## Notes

Client only. It adds to the player's own music slider. The last call of any resource counts; when that resource stops, the game's volume comes back. Call it again with 0 to give the game its volume back yourself.

## Example

```lua
-- A music slider in your settings, from 0 (silent) to 10.
local function applyMusicSetting(level)
    SetMusicVolume(level == 0 and -99 or (level - 10) * 3, 0.5)
end
```

See also: TriggerMusicEventWithHash
