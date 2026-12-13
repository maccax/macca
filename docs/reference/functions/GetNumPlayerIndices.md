---
name: GetNumPlayerIndices
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetNumPlayerIndices

Counts connected players.

```lua
GetNumPlayerIndices(): integer
```

## Returns

Number of players available for index lookup.

## Notes

Server only.

## Example

```lua
print(GetNumPlayerIndices())
```

See also: GetPlayerName
