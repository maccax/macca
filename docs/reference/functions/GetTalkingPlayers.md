---
name: GetTalkingPlayers
kind: function
category: VOICE
status: stable
confidence: verified
---

# GetTalkingPlayers

Lists those heard right now, yourself included: for a list of the voices on the radio, for example.

```lua
GetTalkingPlayers(): table[]
```

## Returns

- `players` (table[]): One table per voice: `serverId`, `level` (0 to 1), `near`, `radio` and `call` (how it is heard).

## Notes

Client only. Needs the voice chat of Macca (`voice_enabled`).

## Example

```lua
for _, p in ipairs(GetTalkingPlayers()) do if p.radio then print('On the radio:', p.serverId) end end
```

See also: IsPlayerTalking
