---
name: GetPedIncidentId
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedIncidentId

Returns the incident ID associated with the ped for the selected key and variant.

```lua
GetPedIncidentId(ped: Ped, entryCode: uint32, option: boolean = false): integer
```

## Parameters

- `ped` (Ped): Live character reference.
- `entryCode` (uint32): Key used to select the incident for the character.
- `option` (boolean): Switch that selects a processing path. What it means in the game is not known yet.

## Returns

integer value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedIncidentId(PlayerPedId(), 0, true))
```
