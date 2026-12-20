---
name: GetNextBlipInfoId
kind: function
category: MAP
status: stable
confidence: strong
---

# GetNextBlipInfoId

Gives the next blip of an icon: there is never one.

```lua
GetNextBlipInfoId(sprite: integer): integer
```

## Parameters

- `sprite` (integer): Read and ignored.

## Returns

Always 0.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(GetNextBlipInfoId(8))
```

See also: GetFirstBlipInfoId
