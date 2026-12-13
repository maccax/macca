---
name: RestorePedHealth
kind: native
category: PED
status: stable
confidence: verified
---

# RestorePedHealth

Restores the ped to maximum health when the game permits healing.

```lua
RestorePedHealth(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

No return value.

## Notes

Client only. Healing is subject to the ped’s current state.

## Example

```lua
RestorePedHealth(PlayerPedId())
```

See also: GetEntityHealth, GetEntityMaxHealth
