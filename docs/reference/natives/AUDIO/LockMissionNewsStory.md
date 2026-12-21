---
name: LockMissionNewsStory
kind: native
category: AUDIO
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
LockMissionNewsStory(newsStory)
```
