---
name: game_scripts
kind: convar
set_with: setr (also sent to every player)
default: all
read_by: player
---

# game_scripts

The scripts of the game that run for the players. all (the default): every script, as in the game alone; game_disabledScripts turns some of them off. minimal: an empty world, only what the player needs to appear, move and be animated; game_enabledScripts turns some of them back on. A script already running when the player arrives stays frozen: it does nothing more.

## Values

all or minimal

## Example

```cfg
setr game_scripts all
```
