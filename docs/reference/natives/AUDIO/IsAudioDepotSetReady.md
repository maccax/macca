---
name: IsAudioDepotSetReady
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsAudioDepotSetReady

Checks whether the reserved audio set has content for the selected depot.

```lua
IsAudioDepotSetReady(audioSet: uint32): boolean
```

## Parameters

- `audioSet` (uint32): Reserved audio set index from 0 to 15.

## Returns

Checks whether the reserved audio set has content for the selected depot.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAudioDepotSetReady(0))
```
