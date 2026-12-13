name 'macca-admin-menu'
author 'Macca'
version '0.4.0'
description "Le menu admin de Macca Games (F6), en page web : joueur, personnage, véhicules, monde, téléportation ; on se déplace menu ouvert"

-- La page construite depuis interface/ (npm run build) : web/ est ce que Chromium sert.
ui_page 'web/index.html'

files {
    'web/index.html',
    'web/assets/*',
}

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}

server_scripts {
    'bootstrap/sv_main.lua',
    'modules/**/sv_*.lua',
}
