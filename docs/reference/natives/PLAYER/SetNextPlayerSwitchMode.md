---
name: SetNextPlayerSwitchMode
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetNextPlayerSwitchMode

Stores the mode to consume on the next player switch. The switch routine restores the default value 11 after taking it.

```lua
SetNextPlayerSwitchMode(switchMode: integer): void
```

## Parameters

- `switchMode` (integer): Mode for the next switch. 11 selects the default path. The full enumeration is unresolved.

## Returns

No return value.
