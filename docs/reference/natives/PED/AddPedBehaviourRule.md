---
name: AddPedBehaviourRule
kind: native
category: PED
status: stable
confidence: verified
---

# AddPedBehaviourRule

Adds a behavior rule if space is available and attempts to apply its settings.

```lua
AddPedBehaviourRule(ped: Ped, pedRule: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `pedRule` (integer): Rule code recognized by the ped catalog.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPedBehaviourRule(PlayerPedId(), 0)
```
