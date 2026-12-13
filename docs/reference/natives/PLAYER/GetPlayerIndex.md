---
name: GetPlayerIndex
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerIndex

Returns the local player index, 0 in single-player.

```lua
GetPlayerIndex(): uint32
```

## Returns

The local player index, 0 in single-player.

## Notes

Client only.

## Example

```lua
print(GetPlayerIndex())
```

See also: PlayerPedId, GetPlayerPerscharInfoHash
