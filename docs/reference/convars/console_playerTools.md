---
name: console_playerTools
kind: convar
set_with: setr (also sent to every player)
default: 0
read_by: player
---

# console_playerTools

Who can open the tools of the F8 console that show the names of your events and functions: Events, Pages and Profile. 0 (the default): those with the right of the command (command.eventmon, command.pagemon, command.profiler; whoever has command has them all). For the others, the button is not there. 1: every player. It hides names from the curious; it does not stop a cheater who brings their own tools.

## Values

0 or 1

## Example

```cfg
setr console_playerTools 0
```
