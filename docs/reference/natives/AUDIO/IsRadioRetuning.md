---
name: IsRadioRetuning
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsRadioRetuning

Reports whether the radio is changing stations.

```lua
IsRadioRetuning(): boolean
```

## Returns

True if the radio is changing stations, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsRadioRetuning())
```
