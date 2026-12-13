---
name: TriggerMusicEventWithHash
kind: native
category: AUDIO
status: experimental
confidence: strong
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

Client only.
