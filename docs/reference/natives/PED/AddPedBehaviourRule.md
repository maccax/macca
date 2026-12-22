---
name: AddPedBehaviourRule
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
AddPedBehaviourRule(ped, pedRule)
```
