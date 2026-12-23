import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// La page du menu, construite dans ../web : c'est ce dossier que le manifeste déclare (files) et que Chromium sert.
export default defineConfig({
  plugins: [svelte()],
  // Chemins relatifs : la page est servie depuis la racine de la ressource, pas depuis un domaine.
  base: './',
  build: {
    outDir: '../web',
    emptyOutDir: true,
    assetsDir: 'assets',
    // Des noms qui ne changent pas : la page est envoyée au joueur par l'empreinte de ses fichiers, pas par leur nom.
    rollupOptions: { output: { entryFileNames: 'assets/[name].js', assetFileNames: 'assets/[name][extname]' } },
  },
});
