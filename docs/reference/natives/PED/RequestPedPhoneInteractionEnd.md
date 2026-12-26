---
name: RequestPedPhoneInteractionEnd
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestPedPhoneInteractionEnd

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the ped to end the phone interaction.

```lua
RequestPedPhoneInteractionEnd(ped: Ped, optionA: boolean, optionB: boolean): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `optionA` (boolean): Selects the alternate processing path.
- `optionB` (boolean): Requests an extra reset with the first option.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestPedPhoneInteractionEnd(PlayerPedId(), true, true)
```
