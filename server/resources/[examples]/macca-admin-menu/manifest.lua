name 'macca-admin-menu'
author 'Macca'
version '0.5.8'
description "Le menu admin de Macca : joueur, personnage, armes, véhicules, personnes, monde, police, téléportation, caméra, joueurs, ressources ; au clavier ou à la manette"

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
