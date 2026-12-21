---
name: GetPlayerRadioStationNameHash
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetPlayerRadioStationNameHash

Returns the name hash of the player's selected radio station or zero if no station record is available.

```lua
GetPlayerRadioStationNameHash(): Hash
```

## Returns

Returns the name hash of the player's selected radio station or zero if no station record is available.

## Notes

Client only. Checked in game on 21/12/2026: the same hash as GetRadioStationName(GetPlayerRadioStationIndex()).

## Example

```lua
print(GetPlayerRadioStationNameHash())
```
