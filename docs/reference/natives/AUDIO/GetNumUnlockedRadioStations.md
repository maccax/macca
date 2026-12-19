---
name: GetNumUnlockedRadioStations
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetNumUnlockedRadioStations

Returns the number of unlocked radio stations.

```lua
GetNumUnlockedRadioStations(): integer
```

## Returns

The current number of unlocked stations.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumUnlockedRadioStations())
```
