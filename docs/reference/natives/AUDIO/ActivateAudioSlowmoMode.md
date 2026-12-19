---
name: ActivateAudioSlowmoMode
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ActivateAudioSlowmoMode

Activates the named slow-motion audio mode.

```lua
ActivateAudioSlowmoMode(modeHash: Hash): void
```

## Parameters

- `modeHash` (Hash): Name key of a slow-motion audio mode.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ActivateAudioSlowmoMode(modeHash)
```

See also: DeactivateAudioSlowmoMode
