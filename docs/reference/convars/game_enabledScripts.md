---
name: game_enabledScripts
kind: convar
set_with: setr (also sent to every player)
default: (empty)
read_by: player
---

# game_enabledScripts

With game_scripts minimal, the scripts of the game that run all the same, by name or by family (see game_disabledScripts): @races, for example. The scripts they rely on come with them.

## Values

names, hashes (0x...) or families (@races), separated by spaces or commas

## Example

```cfg
setr game_enabledScripts "@races @shops"
```
