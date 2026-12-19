---
name: StopCurrentPlayingSpeech
kind: native
category: AUDIO
status: stable
confidence: strong
---

# StopCurrentPlayingSpeech

Interrupts the speech currently playing on the specified ped.

```lua
StopCurrentPlayingSpeech(ped: Ped, stopMode: integer): void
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
StopCurrentPlayingSpeech(PlayerPedId(), 0)
```
