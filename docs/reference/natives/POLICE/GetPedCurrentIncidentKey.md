---
name: GetPedCurrentIncidentKey
kind: native
category: POLICE
status: stable
confidence: verified
---

# GetPedCurrentIncidentKey

Reads the ped's incident-related identifier, also used as the key in an incident update.

```lua
GetPedCurrentIncidentKey(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Reads the ped's incident-related identifier, also used as the key in an incident update.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedCurrentIncidentKey(PlayerPedId()))
```
