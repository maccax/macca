---
name: GetTimecycleModifierIndex
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetTimecycleModifierIndex

Returns the index of the active screen filter (a "timecycle modifier").

```lua
GetTimecycleModifierIndex(): integer
```

## Returns

The index of the active screen filter.

## Notes

Client only.

## Example

```lua
print(GetTimecycleModifierIndex())
```

See also: GetPrevWeatherTypeHashName, SetWeatherType
