---
name: IsPlayerInActiveSpeechList
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsPlayerInActiveSpeechList

Checks whether the local player ped appears in the active speech list.

```lua
IsPlayerInActiveSpeechList(): boolean
```

## Returns

True if the local player's character appears in the active speech list.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerInActiveSpeechList())
```
