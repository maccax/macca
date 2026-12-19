---
name: StopCurrentPlayingAmbientSpeech
kind: native
category: AUDIO
status: stable
confidence: strong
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopCurrentPlayingAmbientSpeech(PlayerPedId(), 0)
```
