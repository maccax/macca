---
name: GetVolumeLocationCount
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetVolumeLocationCount

Returns the current number of volume location slots, including empty slots.

```lua
GetVolumeLocationCount(): uint32
```

## Returns

Returns the current number of volume location slots, including empty slots.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetVolumeLocationCount())
```
