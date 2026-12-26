---
name: CanStartItemInteraction
kind: native
category: TASK
status: experimental
confidence: probable
---

# CanStartItemInteraction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the ped can start the described item interaction.

```lua
CanStartItemInteraction(ped: Ped, interactionData: bytes[72]): (boolean, bytes[72])
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `interactionData` (bytes[72]): Item definition, interaction selection and options.

## Returns

- `allowed` (boolean): True if the ped can start the described item interaction, otherwise false.
- `interactionData` (bytes[72]): Record after the interaction choice may have been resolved.

## Notes

Client only. The interaction descriptor carries item settings and several one-byte options.
