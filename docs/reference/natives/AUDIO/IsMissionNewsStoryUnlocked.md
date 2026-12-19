---
name: IsMissionNewsStoryUnlocked
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsMissionNewsStoryUnlocked

Checks whether the mission news story has been unlocked.

```lua
IsMissionNewsStoryUnlocked(newsStory: integer): boolean
```

## Parameters

- `newsStory` (integer): Identifier of the mission news story to inspect or unlock.

## Returns

True if the mission news story has been unlocked, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMissionNewsStoryUnlocked(0))
```
