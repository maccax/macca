---
name: SetGameScriptEnabled
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# SetGameScriptEnabled

Turns a script of the game off or on for as long as this resource runs: a challenge of the game that starts over your race, for example.

```lua
SetGameScriptEnabled(program: Hash, enabled: boolean): boolean
```

## Parameters

- `program` (Hash): The script of the game, by its name or its hash.
- `enabled` (boolean): false turns it off; true turns it on, even when the server's settings had turned it off.

## Returns

true. An error when this script has not been checked or the game cannot do without it.

## Notes

Client only. Turn it off before it starts its work: stopped halfway, it leaves on screen what it has put there. When the resource stops, the server's settings apply again (game_scripts, game_disabledScripts, game_enabledScripts). When two resources disagree, the script is off. Only the scripts checked in game are accepted, as others of the game depend on one another: 0x9EDAAB12, the timed challenges; 'acthub', the sign-up places of the activities: their characters, their prompts and the vehicles on show go, the tents and tables stay; 'worldshops', the displays of the shops: their prompts, their rings and the welcome go, the shop, its staff and its music stay. Turn these two off as soon as the resource starts: turned back on during a game, the prompts of the shops can stay grey. Ask us for another one.

## Example

```lua
-- No timed challenge of the game while this resource runs.
SetGameScriptEnabled(0x9EDAAB12, false)
```

See also: TerminateThread
