---
name: LockMissionNewsStory
kind: native
category: AUDIO
status: stable
confidence: verified
---

# LockMissionNewsStory

Locks the mission news story and may remove it from the broadcast queue.

```lua
LockMissionNewsStory(newsStory: integer): void
```

## Parameters

- `newsStory` (integer): Mission news story ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
LockMissionNewsStory(0)
```
