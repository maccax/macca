---
name: sync_maxScriptEntities
kind: convar
set_with: set (server only)
default: 50
read_by: server
---

# sync_maxScriptEntities

How many peds, vehicles and objects the scripts of one player can show to every player at a time (CreatePed, CreateVehicle and CreateObject with isNetwork). Beyond that the creation is refused, with a line in the player's console, and nothing else happens. The traffic, the passers-by, the players' own cars and the entities created by the server do not count.

## Values

0 to 64

## Example

```cfg
set sync_maxScriptEntities 50
```
