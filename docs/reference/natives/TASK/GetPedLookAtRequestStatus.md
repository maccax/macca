---
name: GetPedLookAtRequestStatus
kind: native
category: TASK
status: stable
confidence: strong
---

# GetPedLookAtRequestStatus

Returns a status code for the character's look-at request, including when there is no valid request.

```lua
GetPedLookAtRequestStatus(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Returns a status code for the character's look-at request, including when there is no valid request.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedLookAtRequestStatus(PlayerPedId()))
```
