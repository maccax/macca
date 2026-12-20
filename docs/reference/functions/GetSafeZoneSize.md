---
name: GetSafeZoneSize
kind: function
category: HUD
status: stable
confidence: verified
---

# GetSafeZoneSize

Gives the part of the screen scripts may use: all of it.

```lua
GetSafeZoneSize(): number
```

## Returns

Always 1.0.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetSafeZoneSize())
```

See also: DrawRect
