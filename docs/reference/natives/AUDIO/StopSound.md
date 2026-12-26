---
name: StopSound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# StopSound

Stops a sound. It does not release it.

```lua
StopSound(soundId: integer, stopCommand: integer): void
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.
- `stopCommand` (integer): 0, as the game's own clean-up does.

## Returns

No return value.

## Notes

Client only. It can be called since 18/12/2026, with the menu sounds; not tried on its own. It does not release the sound (ReleaseSound).

## Example

```lua
-- this sound stops at once
local function silence(sound)
    StopSound(sound, 0)
    ReleaseSound(sound)
end
```

See also: ReleaseSound
