---
name: SetGameScriptEnabled
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# SetGameScriptEnabled

Turns a script of the game off for a while: a challenge of the game that starts over your race, for example.

```lua
SetGameScriptEnabled(program: Hash, enabled: boolean): boolean
```

## Parameters

- `program` (Hash): The script of the game, by its name or its hash.
- `enabled` (boolean): false turns it off, true gives it back.

## Returns

true. An error when this script has not been checked or the game cannot do without it.

## Notes

Client only. Turn it off before it starts its work: stopped halfway, it leaves on screen what it has put there. It comes back when you say so or when the resource stops. Only the scripts checked in game are accepted, as others of the game depend on one another: 0x9EDAAB12, the timed challenges. Ask us for another one.

## Example

```lua
-- No timed challenge of the game while this resource runs.
SetGameScriptEnabled(0x9EDAAB12, false)
```

See also: TerminateThread
