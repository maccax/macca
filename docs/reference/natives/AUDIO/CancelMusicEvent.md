---
name: CancelMusicEvent
kind: native
category: AUDIO
status: stable
confidence: strong
---

# CancelMusicEvent

Cancels a music event that was prepared and not started. It does not stop a music that plays.

```lua
CancelMusicEvent(eventHash: Hash): boolean
```

## Parameters

- `eventHash` (Hash): The event given to PrepareMusicEvent.

## Returns

true when it was prepared, otherwise false.

## Notes

Client only. Called in game on 18/12/2026 without error. To stop a music, trigger its end event with TriggerMusicEventWithHash.

## Example

```lua
local start = 0x68806E25 -- the hangout loop
PrepareMusicEvent(start)
-- not needed after all:
CancelMusicEvent(start)
```

See also: PrepareMusicEvent, TriggerMusicEventWithHash
