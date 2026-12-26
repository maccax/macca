---
name: GetVolumeLocationCount
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetVolumeLocationCount

Returns the current number of volume location slots, including empty slots.

```lua
GetVolumeLocationCount(): uint32
```

## Returns

The current number of volume location slots, including empty ones.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeLocationCount())
```
