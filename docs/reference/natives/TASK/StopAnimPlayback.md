---
name: StopAnimPlayback
kind: native
category: TASK
status: stable
confidence: strong
---

# StopAnimPlayback

Stops animation playback on the ped.

```lua
StopAnimPlayback(ped: Ped, stopOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `stopOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopAnimPlayback(PlayerPedId(), true)
```
