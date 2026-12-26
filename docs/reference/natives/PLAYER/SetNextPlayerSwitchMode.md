---
name: SetNextPlayerSwitchMode
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetNextPlayerSwitchMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Stores the mode of the next change of character. The change takes it, then puts the default value back, 11.

```lua
SetNextPlayerSwitchMode(switchMode: integer): void
```

## Parameters

- `switchMode` (integer): Mode for the next switch. 11 selects the default path. The full enumeration is not known yet.

## Returns

No return value.
