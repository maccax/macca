---
name: PrepareMusicEvent
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PrepareMusicEvent

Prepares a music event of the game, so that TriggerMusicEventWithHash starts it at once.

```lua
PrepareMusicEvent(eventHash: Hash): boolean
```

## Parameters

- `eventHash` (Hash): Hash of a music event of the game (start of PE_HANGOUT_LOOP_MX: 0x68806E25).

## Returns

true once the event is prepared; ask again until true.

## Notes

Client only. Seen in game on 18/12/2026: used before each of the 13 pieces of music started. A preparation that is not played is withdrawn by 14635 (still experimental).

## Example

```lua
-- The hangout loop (PE_HANGOUT_LOOP_MX): prepare its start, start it, later its end event.
local start, stop = 0x68806E25, 0xDECF8C2E
while not PrepareMusicEvent(start) do Wait(100) end
TriggerMusicEventWithHash(start)
-- Later:
TriggerMusicEventWithHash(stop)
```
