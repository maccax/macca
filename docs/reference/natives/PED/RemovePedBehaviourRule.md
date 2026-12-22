---
name: RemovePedBehaviourRule
kind: native
category: PED
status: stable
confidence: verified
---

# RemovePedBehaviourRule

Removes a registered behavior rule and updates the ped if it was present.

```lua
RemovePedBehaviourRule(ped: Ped, pedRule: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `pedRule` (integer): Rule code recognized by the ped catalog.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedBehaviourRule(PlayerPedId(), 0)
```
