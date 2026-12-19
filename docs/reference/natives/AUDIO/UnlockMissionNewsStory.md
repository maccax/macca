---
name: UnlockMissionNewsStory
kind: native
category: AUDIO
status: stable
confidence: strong
---

# UnlockMissionNewsStory

Unlocks a mission news story for broadcast.

```lua
UnlockMissionNewsStory(newsStory: integer): void
```

## Parameters

- `newsStory` (integer): Identifier of the mission news story to inspect or unlock.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnlockMissionNewsStory(0)
```
