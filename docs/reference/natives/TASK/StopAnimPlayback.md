---
name: StopAnimPlayback
kind: native
category: TASK
status: experimental
confidence: probable
---

# StopAnimPlayback

Stops animation playback on the ped.

```lua
StopAnimPlayback(ped: Ped, stopOption: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `stopOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
