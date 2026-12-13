---
name: StopCurrentPlayingSpeech
kind: native
category: AUDIO
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
