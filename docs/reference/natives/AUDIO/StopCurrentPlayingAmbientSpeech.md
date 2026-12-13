---
name: StopCurrentPlayingAmbientSpeech
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# StopCurrentPlayingAmbientSpeech

Interrupts the ped's current ambient speech.

```lua
StopCurrentPlayingAmbientSpeech(ped: Ped, stopMode: integer): void
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `stopMode` (integer): Speech interruption mode. The effect of other modes is unconfirmed. Observed examples include 0.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
