name 'macca-example-loop'
author 'Macca'
version '1.0.0'
description 'Exemple : des boucles par image (compter les images, tenir une native « this frame »)'

shared_scripts {
    'bootstrap/sh_main.lua',
}

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}
