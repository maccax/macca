---
name: GetAllPeds
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetAllPeds

Lists the peds: on the server, the players and the shared passers-by; on the client, those in your game.

```lua
GetAllPeds(): {Ped}
```

## Returns

The peds.

## Notes

Client and server. On the client, the same as GetGamePool('CPed'). The list is made anew at each call.

## Example

```lua
print(#GetAllPeds())
```

See also: GetAllVehicles, GetGamePool
