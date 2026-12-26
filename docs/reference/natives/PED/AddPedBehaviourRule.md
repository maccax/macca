---
name: AddPedBehaviourRule
kind: native
category: PED
status: experimental
confidence: verified
---

# AddPedBehaviourRule

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
