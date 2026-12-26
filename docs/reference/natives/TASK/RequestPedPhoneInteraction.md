---
name: RequestPedPhoneInteraction
kind: native
category: TASK
status: experimental
confidence: strong
---

# RequestPedPhoneInteraction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a phone interaction using the supplied settings and zero defaults for the rest.

```lua
RequestPedPhoneInteraction(ped: Ped, code: integer, amount: number, optionA: boolean, link: int64, optionB: boolean): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `code` (integer): Interaction code, -1 allows a lookup without a specific code.
- `amount` (number): Interaction parameter, unknown unit.
- `optionA` (boolean): Selects the alternate processing path.
- `link` (int64): Engine-provided 64-bit link value.
- `optionB` (boolean): Option copied to the interaction request.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- code: interaction code, -1 allows a lookup without a specific code
-- link: engine-provided 64-bit link value
RequestPedPhoneInteraction(PlayerPedId(), code, 1.0, true, link, true)
```
