name 'macca-admin-menu'
author 'Macca'
version '0.6.2'
description "The admin menu of Macca: player, character, weapons, vehicles, people, world, police, teleport, camera, players, resources; with a keyboard or a gamepad"

-- The page, built from interface/ (npm run build): web/ is what the game shows.
ui_page 'web/index.html'

files {
    'web/index.html',
    'web/assets/*',
}

shared_scripts {
    'bootstrap/sh_main.lua',
    'locales/*.lua',
}

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}

server_scripts {
    'bootstrap/sv_main.lua',
    'modules/**/sv_*.lua',
}
