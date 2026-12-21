---
name: GetCurrentRadioGenreHash
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetCurrentRadioGenreHash

Returns the track genre hash, falling back to the station genre. Returns the unspecified genre without a controller and zero if the record is missing.

```lua
GetCurrentRadioGenreHash(): Hash
```

## Returns

Returns the track genre hash, falling back to the station genre. Returns the unspecified genre without a controller and zero if the record is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCurrentRadioGenreHash())
```
