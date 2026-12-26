---
name: LockMissionNewsStory
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# LockMissionNewsStory

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
