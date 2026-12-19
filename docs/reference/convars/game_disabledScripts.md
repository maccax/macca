---
name: game_disabledScripts
kind: convar
set_with: setr (also sent to every player)
default: (empty)
read_by: player
---

# game_disabledScripts

With game_scripts all, the scripts of the game turned off for every player. A family turns off everything of its kind: street_encounters, missions, robberies, character_switch, minigames, shops, races, police, hideouts, activity_places, storefronts, encounter_launchers. Only the scripts checked in game are accepted; the others are refused, with a line in the player's log. A script is turned off when the player arrives: what it already placed stays. A resource, such as a game mode, can decide otherwise while it runs: see SetGameScriptEnabled.

## Values

names, hashes (0x...) or families (@races), separated by spaces or commas

## Example

```cfg
setr game_disabledScripts "acthub 0x9EDAAB12"
```
