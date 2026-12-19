---
name: DisablePedPainAudio
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DisablePedPainAudio(PlayerPedId(), true)
```
