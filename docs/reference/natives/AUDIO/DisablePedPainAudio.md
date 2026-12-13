---
name: DisablePedPainAudio
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# DisablePedPainAudio

Enables or suppresses the ped's pain sounds.

```lua
DisablePedPainAudio(ped: Ped, disabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `disabled` (boolean): True applies the named audio suppression. False lifts it. Observed examples include false, true.

## Returns

No direct return value.

## Notes

Client only.
