---
name: GetPlayerFromIndex
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerFromIndex

Looks up a connected player by zero-based list position.

```lua
GetPlayerFromIndex(index: integer): string?
```

## Parameters

- `index` (integer): Zero-based position in the requested list.

## Returns

Server ID as a decimal string, or nil outside the list.

## Notes

Server only.

## Example

```lua
for i = 0, GetNumPlayerIndices() - 1 do print(GetPlayerFromIndex(i)) end
```

See also: GetPlayerName, GetPlayers
