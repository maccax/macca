-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : the settings of the admin menu, read on both sides

-- The texts: English is in the code, another language in locales/. Each player reads the language of their launcher; the console of the server, the server's own.
Locales = {}
local words
function T(text)
    if not words then
        local language = IsDuplicityVersion() and GetConvar('server_locale', 'en') or GetPlayerLanguage and GetPlayerLanguage() or 'en'
        words = Locales[language:sub(1, 2)] or {}
    end
    return words[text] or text
end
-- The words of this language, for the page.
function Words() T('') return words end

Config = {
    -- The default key of the menu (RegisterKeyMapping).
    key = 'F6',
    -- With a gamepad: the button to hold, then the one that opens. Alone, they stay with the game.
    pad_hold = 'RB',
    pad_open = 'DPAD_LEFT',
    -- Teleport: how far "Move forward" goes and how high "Move up" goes, in metres.
    forward = 50.0,
    up = 20.0,
    -- How many places can be saved.
    places = 10,
    -- The right that opens the menu and allows its actions on the server (the menu is closed to the
    -- players without it). It is the one of the command adminmenu: "add_ace group.admin command allow" gives it with every
    -- command, "add_ace <group> command.adminmenu allow" gives it alone.
    right = 'command.adminmenu',
}
