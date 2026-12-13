---
name: PlayerId
kind: function
category: PLAYER
status: stable
confidence: verified
---

# PlayerId

Reads the local player index.

```lua
PlayerId(): integer
```

## Returns

Local index, or 0 when no local player is available.

## Notes

Client only.

## Example

```lua
print(PlayerId(), PlayerPedId())
```

See also: PlayerPedId, GetPlayerServerId
