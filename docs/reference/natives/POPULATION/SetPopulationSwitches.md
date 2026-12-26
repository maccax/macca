---
name: SetPopulationSwitches
kind: native
category: POPULATION
status: experimental
confidence: strong
---

# SetPopulationSwitches

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the selected population switches. Mask bits 1, 2 and 4 select the three channels independently.

```lua
SetPopulationSwitches(enabled: boolean, mask: uint32): void
```

## Parameters

- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `mask` (uint32): Channels to change. Combine 1, 2 and 4 as needed.

## Returns

No return value.
