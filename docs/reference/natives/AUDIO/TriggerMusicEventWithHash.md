---
name: TriggerMusicEventWithHash
kind: native
category: AUDIO
status: stable
confidence: verified
---

# TriggerMusicEventWithHash

Triggers the named music event and returns the audio system's acknowledgement.

```lua
TriggerMusicEventWithHash(eventHash: Hash): boolean
```

## Parameters

- `eventHash` (Hash): Name key of the music event to trigger.

## Returns

The music system's boolean acknowledgement of the event request.

## Notes

Client only. Seen in game on 18/12/2026: 13 different pieces of music started and stopped by their start and end events. True means the event was dispatched, not that music is heard. Each piece has its own end event.

## Example

```lua
-- The hangout loop (PE_HANGOUT_LOOP_MX): prepare its start, start it, later its end event.
local start, stop = 0x68806E25, 0xDECF8C2E
while not PrepareMusicEvent(start) do Wait(100) end
TriggerMusicEventWithHash(start)
-- Later:
TriggerMusicEventWithHash(stop)
```
