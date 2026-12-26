---
name: GetVolumeLocationCount
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetVolumeLocationCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
