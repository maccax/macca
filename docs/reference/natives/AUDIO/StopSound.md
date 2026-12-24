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

Client only. Opened with the menu sounds on 18/12/2026; not tried on its own. It does not release the sound (ReleaseSound).

## Example

```lua
-- this sound stops at once
local function silence(sound)
    StopSound(sound, 0)
    ReleaseSound(sound)
end
```

See also: ReleaseSound
