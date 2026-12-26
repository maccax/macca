---
name: RequestLawResponseForPed
kind: native
category: LAW
status: stable
confidence: strong
---

# RequestLawResponseForPed

Requests a law response for the specified character. Returns the response ID or -1 on failure.

```lua
RequestLawResponseForPed(ped: Ped, lawKey: integer, responseKey: integer): integer
```

## Parameters

- `ped` (Ped): Current ped handle.
- `lawKey` (integer): Recognized law key, or zero to leave it unspecified.
- `responseKey` (integer): Valid law response key, or zero for a context-dependent choice.

## Returns

The law response ID for this character, or -1 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RequestLawResponseForPed(PlayerPedId(), 0, 0))
```
