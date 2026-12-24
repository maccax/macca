# Sounds of the interface

The sounds of the menus, the phone and the things a player uses: 378 sounds in 30 sets, for [RequestSoundSet](natives/AUDIO/RequestSoundSet.md) and [CreateSound](natives/AUDIO/CreateSound.md).
The length is in seconds, measured in the game.

```lua
-- client: the sound of a choice, from the menus of the game
CreateThread(function()
    local set = RequestSoundSet('HOME_MENU_SOUNDSET', false)
    if set < 0 then return end
    LoadSoundSet(set)
    while not HasSoundSetLoaded(set) do Wait(0) end
    local sound = CreateSound(set, 'ACCEPT')
    if sound >= 0 then PlaySound(sound) end
    Wait(1000)
    ReleaseSound(sound)
    ReleaseSoundSet(set)
end)
```

## Cash machine

`ATM_Frontend_Sounds`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.20 |
| `Withdraw` | Withdraw money | 0.16 |
| `select` | Select | 0.16 |
| `nav` | Move | 0.16 |
| `amount_decrease` | Lower the amount | 0.16 |
| `amount_increase` | Raise the amount | 0.20 |
| `button_press` | Button | 0.24 |

Without a known name: `0x479aaadc`, `0x667c6dcf`, `0x76956e8b`, `0x84f8cae5`, `0xc01ca586`, `0xcb6af010`, `0xcdcc9901`, `0xfb4f0dd6`.

## Home menu

`HOME_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.34 |
| `CONFIG_LEFT` | Change a setting, left | 0.21 |
| `NAV_ERROR` | Not possible | 1.57 |
| `NAV_RIGHT` | Right | 0.20 |
| `NAV_LEFT` | Left | 0.20 |
| `ACCEPT` | Confirm | 0.50 |
| `CONFIG_RIGHT` | Change a setting, right | 0.20 |
| `BUMPER_LEFT` | Previous tab | 0.20 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.17 |
| `NAV_UP` | Up | 0.12 |
| `ACCOUNT_PICKER` | Change account | 0.57 |

## Radio wheel

`INVENTORY_RADIO_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `NAV_WHEEL` | Weapon wheel, next slot | 0.16 |
| `PREV_ITEM` | Previous item | 0.16 |
| `SELECT_RIGHT` | Select, right | 0.54 |
| `BACK` | Back | 0.29 |
| `CONFIG_LEFT` | Change a setting, left | 0.16 |
| `NAV_ERROR` | Not possible | 1.73 |
| `TOGGLE_STATS` | Show the details | 0.54 |
| `NEXT_ITEM` | Next item | 0.17 |
| `NAV_RIGHT` | Right | 0.17 |
| `NAV_LEFT` | Left | 0.17 |
| `SELECT_UP` | Select, up | 0.54 |
| `ACCEPT` | Confirm | 0.81 |
| `CONFIG_RIGHT` | Change a setting, right | 0.26 |
| `SELECT_LEFT` | Select, left | 0.89 |
| `BUMPER_LEFT` | Previous tab | 0.30 |
| `NAV_DOWN` | Down | 0.22 |
| `BUMPER_RIGHT` | Next tab | 0.30 |
| `SELECT_DOWN` | Select, down | 0.89 |
| `NAV_UP` | Up | 0.17 |

Without a known name: `0x6d86e990`, `0xe5b65c75`.

## Inventory tray

`INVENTORY_TRAY_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `PREV_ITEM` | Previous item | 0.43 |
| `BACK` | Back | 0.37 |
| `CONFIG_LEFT` | Change a setting, left | 0.19 |
| `NAV_ERROR` | Not possible | 2.37 |
| `NEXT_ITEM` | Next item | 0.49 |
| `NAV_RIGHT` | Right | 0.24 |
| `NAV_LEFT` | Left | 0.24 |
| `ACCEPT` | Confirm | 0.73 |
| `CONFIG_RIGHT` | Change a setting, right | 0.24 |
| `BUMPER_LEFT` | Previous tab | 0.29 |
| `NAV_DOWN` | Down | 0.18 |
| `BUMPER_RIGHT` | Next tab | 0.34 |
| `NAV_UP` | Up | 0.18 |

## Weapon wheel

`INVENTORY_WEAPON_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `EXIT_MOD` | Leave the weapon pieces | 0.58 |
| `NAV_WHEEL` | Weapon wheel, next slot | 0.24 |
| `AMMO` | Ammunition | 0.58 |
| `PREV_ITEM` | Previous item | 0.47 |
| `SELECT_RIGHT` | Select, right | 0.55 |
| `BACK` | Back | 0.26 |
| `CONFIG_LEFT` | Change a setting, left | 0.16 |
| `NAV_ERROR` | Not possible | 1.45 |
| `TOGGLE_STATS` | Show the details | 0.51 |
| `NEXT_ITEM` | Next item | 0.31 |
| `NAV_RIGHT` | Right | 0.18 |
| `NAV_LEFT` | Left | 0.18 |
| `SELECT_UP` | Select, up | 0.57 |
| `ACCEPT` | Confirm | 0.48 |
| `CONFIG_RIGHT` | Change a setting, right | 0.18 |
| `SELECT_LEFT` | Select, left | 0.57 |
| `TOGGLE_FLASHLIGHT` | Flashlight | 0.44 |
| `BUMPER_LEFT` | Previous tab | 0.22 |
| `TOGGLE_SUPPRESSOR` | Suppressor | 0.76 |
| `NAV_DOWN` | Down | 0.14 |
| `DROP_WEAPON` | Drop the weapon | 0.53 |
| `DROP_ITEM` | Drop the item | 0.57 |
| `BUMPER_RIGHT` | Next tab | 0.23 |
| `SELECT_DOWN` | Select, down | 0.69 |
| `ENTER_MOD` | Open the weapon pieces | 0.54 |
| `NAV_UP` | Up | 0.14 |
| `STOW_LONGARM` | Put the long gun away | 0.54 |

Without a known name: `0x6d86e990`, `0xe5b65c75`.

## Map menu

`MAP_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `LIST_ITEM_SELECT` | Pick in the list | 0.17 |
| `TOGGLE_INTERIORS` | Show the interiors | 0.41 |
| `BACK` | Back | 0.33 |
| `CONFIG_LEFT` | Change a setting, left | 0.16 |
| `NAV_ERROR` | Not possible | 1.53 |
| `NAV_RIGHT` | Right | 0.16 |
| `NAV_LEFT` | Left | 0.16 |
| `ACCEPT` | Confirm | 0.50 |
| `CONFIG_RIGHT` | Change a setting, right | 0.16 |
| `CHANGE_VIEW` | Change the view | 0.45 |
| `BUMPER_LEFT` | Previous tab | 0.16 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.16 |
| `ENTER_LIST` | Open the list | 0.57 |
| `RESET` | Reset | 3.20 |
| `NAV_UP` | Up | 0.13 |

Without a known name: `0x13d24812`, `0x15251b10`, `0x35338d3a`, `0x498c1e2f`, `0x5afbafcc`, `0x680b2e0b`, `0x72ee52b6`, `0xacda34f4`, `0xdedfd8b6`, `0xe5b65c75`.

## Light metal ladder

`METAL_LIGHT_LADDER`

| Sound | What it is | Length |
|---|---|---|
| `Hand` | Hand on a rung | 0.37 |
| `slide_down` | Slide down | loops |

Without a known name: `0x5452f794`.

## Solid metal ladder

`METAL_SOLID_LADDER`

| Sound | What it is | Length |
|---|---|---|
| `Hand` | Hand on a rung | 0.52 |
| `slide_down` | Slide down | loops |

Without a known name: `0x5452f794`.

## Pause menu

`PAUSE_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `DELETE` | Delete | 0.88 |
| `BACK` | Back | 0.42 |
| `CONFIG_LEFT` | Change a setting, left | 0.21 |
| `NAV_ERROR` | Not possible | 2.45 |
| `select` | Select | 0.88 |
| `NAV_RIGHT` | Right | 0.21 |
| `NAV_LEFT` | Left | 0.26 |
| `ACCEPT` | Confirm | 0.79 |
| `CONFIG_RIGHT` | Change a setting, right | 0.26 |
| `BUMPER_LEFT` | Previous tab | 0.26 |
| `NAV_DOWN` | Down | 0.21 |
| `BUMPER_RIGHT` | Next tab | 0.26 |
| `RESTORE_ALL` | Restore everything | 0.63 |
| `RESTORE_DEFAULT` | Restore the default | 0.63 |
| `NAV_UP` | Up | 0.17 |

Without a known name: `0x4244a53d`.

## Phone, BuckMe

`PHONE_APP_BUCKME_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.68 |
| `CONFIG_LEFT` | Change a setting, left | 0.24 |
| `NAV_ERROR` | Not possible | 0.24 |
| `NAV_RIGHT` | Right | 0.42 |
| `NAV_LEFT` | Left | 0.37 |
| `ACCEPT` | Confirm | 1.37 |
| `CONFIG_RIGHT` | Change a setting, right | 0.21 |
| `BUMPER_LEFT` | Previous tab | 0.15 |
| `NAV_DOWN` | Down | 0.15 |
| `BUMPER_RIGHT` | Next tab | 0.19 |
| `NAV_UP` | Up | 0.19 |

## Phone, camera

`PHONE_APP_CAMERA_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.82 |
| `NAV_ERROR` | Not possible | 0.25 |
| `NAV_RIGHT` | Right | 0.53 |
| `NAV_LEFT` | Left | 0.49 |
| `ACCEPT` | Confirm | 1.42 |
| `BUMPER_LEFT` | Previous tab | 0.20 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.13 |
| `NAV_UP` | Up | 0.13 |

## Phone, contacts

`PHONE_APP_CONTACTS_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.50 |
| `CONFIG_LEFT` | Change a setting, left | 0.17 |
| `NAV_ERROR` | Not possible | 0.17 |
| `NAV_RIGHT` | Right | 0.34 |
| `NAV_LEFT` | Left | 0.29 |
| `ACCEPT` | Confirm | 0.87 |
| `CONFIG_RIGHT` | Change a setting, right | 0.16 |
| `BUMPER_LEFT` | Previous tab | 0.12 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.12 |
| `NAV_UP` | Up | 0.12 |

## Phone, Da City Coin

`PHONE_APP_DACITYCOIN_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.54 |
| `CONFIG_LEFT` | Change a setting, left | 0.21 |
| `NAV_ERROR` | Not possible | 0.21 |
| `NAV_RIGHT` | Right | 0.37 |
| `NAV_LEFT` | Left | 0.34 |
| `ACCEPT` | Confirm | 0.92 |
| `CONFIG_RIGHT` | Change a setting, right | 0.17 |
| `BUMPER_LEFT` | Previous tab | 0.13 |
| `NAV_DOWN` | Down | 0.13 |
| `BUMPER_RIGHT` | Next tab | 0.13 |
| `NAV_UP` | Up | 0.13 |

## Phone, fitness

`PHONE_APP_FITNESS_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.59 |
| `CONFIG_LEFT` | Change a setting, left | 0.20 |
| `NAV_ERROR` | Not possible | 0.20 |
| `NAV_RIGHT` | Right | 0.38 |
| `NAV_LEFT` | Left | 0.29 |
| `ACCEPT` | Confirm | 1.33 |
| `CONFIG_RIGHT` | Change a setting, right | 0.17 |
| `BUMPER_LEFT` | Previous tab | 0.12 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.12 |
| `NAV_UP` | Up | 0.13 |

## Phone, gallery

`PHONE_APP_GALLERY_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.49 |
| `CONFIG_LEFT` | Change a setting, left | 0.13 |
| `NAV_ERROR` | Not possible | 0.13 |
| `NAV_RIGHT` | Right | 0.33 |
| `NAV_LEFT` | Left | 0.37 |
| `ACCEPT` | Confirm | 1.05 |
| `CONFIG_RIGHT` | Change a setting, right | 0.20 |
| `BUMPER_LEFT` | Previous tab | 0.12 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.12 |
| `NAV_UP` | Up | 0.12 |

## Phone, news

`PHONE_APP_NEWS_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.46 |
| `CONFIG_LEFT` | Change a setting, left | 0.17 |
| `NAV_ERROR` | Not possible | 0.13 |
| `NAV_RIGHT` | Right | 0.33 |
| `NAV_LEFT` | Left | 0.29 |
| `ACCEPT` | Confirm | 0.87 |
| `CONFIG_RIGHT` | Change a setting, right | 0.17 |
| `BUMPER_LEFT` | Previous tab | 0.12 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.12 |
| `NAV_UP` | Up | 0.12 |

## Phone, property

`PHONE_APP_PROPERTY_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.57 |
| `CONFIG_LEFT` | Change a setting, left | 0.18 |
| `NAV_ERROR` | Not possible | 0.18 |
| `NAV_RIGHT` | Right | 0.35 |
| `NAV_LEFT` | Left | 0.35 |
| `ACCEPT` | Confirm | 0.99 |
| `CONFIG_RIGHT` | Change a setting, right | 0.22 |
| `BUMPER_LEFT` | Previous tab | 0.13 |
| `NAV_DOWN` | Down | 0.13 |
| `BUMPER_RIGHT` | Next tab | 0.14 |
| `NAV_UP` | Up | 0.14 |

## Phone, RydeMe

`PHONE_APP_RYDEME_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.64 |
| `CONFIG_LEFT` | Change a setting, left | 0.21 |
| `NAV_ERROR` | Not possible | 0.21 |
| `NAV_RIGHT` | Right | 0.44 |
| `NAV_LEFT` | Left | 0.39 |
| `ACCEPT` | Confirm | 1.12 |
| `CONFIG_RIGHT` | Change a setting, right | 0.26 |
| `BUMPER_LEFT` | Previous tab | 0.22 |
| `NAV_DOWN` | Down | 0.17 |
| `BUMPER_RIGHT` | Next tab | 0.17 |
| `NAV_UP` | Up | 0.17 |

## Phone, Scooter Bros

`PHONE_APP_SCOOTERBROS_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.74 |
| `CONFIG_LEFT` | Change a setting, left | 0.18 |
| `NAV_ERROR` | Not possible | 0.18 |
| `NAV_RIGHT` | Right | 0.36 |
| `NAV_LEFT` | Left | 0.36 |
| `ACCEPT` | Confirm | 0.98 |
| `CONFIG_RIGHT` | Change a setting, right | 0.18 |
| `BUMPER_LEFT` | Previous tab | 0.16 |
| `NAV_DOWN` | Down | 0.16 |
| `BUMPER_RIGHT` | Next tab | 0.16 |
| `NAV_UP` | Up | 0.16 |

## Phone, settings

`PHONE_APP_SETTINGS_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.48 |
| `CONFIG_LEFT` | Change a setting, left | 0.14 |
| `NAV_ERROR` | Not possible | 0.14 |
| `NAV_RIGHT` | Right | 0.31 |
| `NAV_LEFT` | Left | 0.31 |
| `ACCEPT` | Confirm | 1.07 |
| `CONFIG_RIGHT` | Change a setting, right | 0.21 |
| `BUMPER_LEFT` | Previous tab | 0.17 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.12 |
| `NAV_UP` | Up | 0.12 |

## Phone, Snapmatic

`PHONE_APP_SNAPMATIC_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.68 |
| `CONFIG_LEFT` | Change a setting, left | 0.25 |
| `NAV_ERROR` | Not possible | 0.25 |
| `NAV_RIGHT` | Right | 0.47 |
| `NAV_LEFT` | Left | 0.47 |
| `ACCEPT` | Confirm | 1.26 |
| `CONFIG_RIGHT` | Change a setting, right | 0.21 |
| `OPTION` | Option | 0.53 |
| `BUMPER_LEFT` | Previous tab | 0.17 |
| `NAV_DOWN` | Down | 0.17 |
| `BUMPER_RIGHT` | Next tab | 0.17 |
| `NAV_UP` | Up | 0.17 |

## Phone

`PHONE_APP_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.44 |
| `CONFIG_LEFT` | Change a setting, left | 0.16 |
| `NAV_ERROR` | Not possible | 0.16 |
| `NAV_RIGHT` | Right | 0.34 |
| `NAV_LEFT` | Left | 0.29 |
| `ACCEPT` | Confirm | 0.93 |
| `CONFIG_RIGHT` | Change a setting, right | 0.17 |
| `OPTION` | Option | 0.34 |
| `BUMPER_LEFT` | Previous tab | 0.12 |
| `NAV_DOWN` | Down | 0.13 |
| `BUMPER_RIGHT` | Next tab | 0.13 |
| `NAV_UP` | Up | 0.13 |

## Phone, weather

`PHONE_APP_WEATHER_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.49 |
| `CONFIG_LEFT` | Change a setting, left | 0.17 |
| `NAV_ERROR` | Not possible | 0.17 |
| `NAV_RIGHT` | Right | 0.34 |
| `NAV_LEFT` | Left | 0.30 |
| `ACCEPT` | Confirm | 0.98 |
| `CONFIG_RIGHT` | Change a setting, right | 0.17 |
| `BUMPER_LEFT` | Previous tab | 0.17 |
| `NAV_DOWN` | Down | 0.13 |
| `BUMPER_RIGHT` | Next tab | 0.12 |
| `NAV_UP` | Up | 0.12 |

## Phone, WhatUp

`PHONE_APP_WHATUP_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.77 |
| `CONFIG_LEFT` | Change a setting, left | 0.21 |
| `NAV_ERROR` | Not possible | 0.17 |
| `REMOVE_DESTINATION` | Remove the destination | 2.59 |
| `NAV_RIGHT` | Right | 0.46 |
| `NAV_LEFT` | Left | 0.41 |
| `ACCEPT` | Confirm | 0.99 |
| `CONFIG_RIGHT` | Change a setting, right | 0.25 |
| `SET_DESTINATION` | Set a destination | 1.53 |
| `BUMPER_LEFT` | Previous tab | 0.21 |
| `NAV_DOWN` | Down | 0.12 |
| `BUMPER_RIGHT` | Next tab | 0.12 |
| `NAV_UP` | Up | 0.08 |

## Photo mode

`PHOTO_MODE_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.28 |
| `CONFIG_LEFT` | Change a setting, left | 0.16 |
| `NAV_ERROR` | Not possible | 1.63 |
| `NAV_RIGHT` | Right | 0.16 |
| `NAV_LEFT` | Left | 0.21 |
| `ACCEPT` | Confirm | 0.74 |
| `CONFIG_RIGHT` | Change a setting, right | 0.21 |
| `BUMPER_LEFT` | Previous tab | 0.21 |
| `Take_Screenshot` | Take a photo | 0.50 |
| `NAV_DOWN` | Down | 0.17 |
| `BUMPER_RIGHT` | Next tab | 0.17 |
| `RESTORE_DEFAULT` | Restore the default | 0.53 |
| `NAV_UP` | Up | 0.13 |
| `HIDE_UI` | Hide the display | 0.53 |
| `DELETE_LIGHT` | Remove a light | 0.53 |

Without a known name: `0x96a2bab7`, `0xb84cd448`.

## Progress menu

`PROGRESS_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.30 |
| `CONFIG_LEFT` | Change a setting, left | 0.16 |
| `NAV_ERROR` | Not possible | 1.61 |
| `NAV_RIGHT` | Right | 0.16 |
| `NAV_LEFT` | Left | 0.16 |
| `ACCEPT` | Confirm | 0.51 |
| `CONFIG_RIGHT` | Change a setting, right | 0.23 |
| `BUMPER_LEFT` | Previous tab | 0.19 |
| `NAV_DOWN` | Down | 0.19 |
| `BUMPER_RIGHT` | Next tab | 0.19 |
| `NAV_UP` | Up | 0.19 |

## Online store

`ROCKSTAR_STORE_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.47 |
| `CONFIG_LEFT` | Change a setting, left | 0.17 |
| `NAV_ERROR` | Not possible | 1.95 |
| `select` | Select | 0.56 |
| `NAV_RIGHT` | Right | 0.17 |
| `NAV_LEFT` | Left | 0.17 |
| `ACCEPT` | Confirm | 0.48 |
| `CONFIG_RIGHT` | Change a setting, right | 0.24 |
| `BUMPER_LEFT` | Previous tab | 0.24 |
| `NAV_DOWN` | Down | 0.20 |
| `BUMPER_RIGHT` | Next tab | 0.24 |
| `RESTORE_ALL` | Restore everything | 0.85 |
| `RESTORE_DEFAULT` | Restore the default | 0.85 |
| `NAV_UP` | Up | 0.13 |

## Settings menu

`SETTINGS_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `HOLD_ACCEPT` | Hold to confirm | 0.55 |
| `BACK` | Back | 0.30 |
| `CONFIG_LEFT` | Change a setting, left | 0.09 |
| `NAV_ERROR` | Not possible | 1.49 |
| `NAV_RIGHT` | Right | 0.17 |
| `NAV_LEFT` | Left | 0.22 |
| `ACCEPT` | Confirm | 0.47 |
| `CONFIG_RIGHT` | Change a setting, right | 0.09 |
| `BUMPER_LEFT` | Previous tab | 0.22 |
| `NAV_DOWN` | Down | 0.17 |
| `BUMPER_RIGHT` | Next tab | 0.30 |
| `RESTORE_ALL` | Restore everything | 0.77 |
| `RESTORE_DEFAULT` | Restore the default | 0.77 |
| `NAV_UP` | Up | 0.17 |

## Shop menu

`SHOP_MENU_SOUNDSET`

| Sound | What it is | Length |
|---|---|---|
| `BACK` | Back | 0.36 |
| `CONFIG_LEFT` | Change a setting, left | 0.13 |
| `NAV_ERROR` | Not possible | 1.62 |
| `select` | Select | 0.65 |
| `TOGGLE_STATS` | Show the details | 0.65 |
| `NAV_RIGHT` | Right | 0.22 |
| `NAV_LEFT` | Left | 0.22 |
| `ACCEPT` | Confirm | 0.46 |
| `CONFIG_RIGHT` | Change a setting, right | 0.05 |
| `BUMPER_LEFT` | Previous tab | 0.16 |
| `NAV_DOWN` | Down | 0.11 |
| `BUMPER_RIGHT` | Next tab | 0.16 |
| `NAV_UP` | Up | 0.11 |
| `SELECT_ERROR` | Cannot select | 2.13 |

## Wooden ladder

`WOODEN_LADDER`

| Sound | What it is | Length |
|---|---|---|
| `Hand` | Hand on a rung | 0.37 |
| `slide_down` | Slide down | loops |

Without a known name: `0x5452f794`.
