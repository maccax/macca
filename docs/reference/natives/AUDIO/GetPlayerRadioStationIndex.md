---
name: GetPlayerRadioStationIndex
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetPlayerRadioStationIndex

Returns the index of the player's radio station.

```lua
GetPlayerRadioStationIndex(): integer
```

## Returns

The index of the player's radio station.

## Notes

Client only.

## Example

```lua
print(GetPlayerRadioStationIndex())
```

See also: IsRadioRetuning, DoesPlayerVehHaveRadio
