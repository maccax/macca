---
name: IsPlayerVoiceMuted
kind: function
category: VOICE
status: stable
confidence: verified
---

# IsPlayerVoiceMuted

Tells whether a script silenced a player.

```lua
IsPlayerVoiceMuted(player: integer|string): boolean
```

## Parameters

- `player` (integer or string): ID of the player on the server.

## Returns

- `muted` (boolean): true when a script silenced them.

## Notes

Server only.

## Example

```lua
print(IsPlayerVoiceMuted(1))
```

See also: SetPlayerVoiceMuted
