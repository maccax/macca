---
name: IsSoundPrepared
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsSoundPrepared

Tells whether a created sound is prepared.

```lua
IsSoundPrepared(soundId: integer): boolean
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.

## Returns

True once the sound is prepared.

## Notes

Client only. Opened with the menu sounds on 18/12/2026; not tried on its own.

## Example

```lua
while not IsSoundPrepared(sound) do Wait(0) end
```

See also: CreateSound, PrepareSound
