import { build, context, type BuildOptions } from 'esbuild';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig, type Plugin } from 'vite';

/** Les scripts du jeu et du serveur : un fichier par côté, à la racine de la ressource. */
function scripts(): Plugin {
  const sides = ['client', 'server'].map((side): BuildOptions => ({
    entryPoints: [`src/${side}/main.ts`],
    outfile: `${side}.js`,
    bundle: true,
    format: 'iife',
    target: 'es2023',
    charset: 'utf8',
  }));
  return {
    name: 'macca-scripts',
    // « npm run dev » : refaits à chaque changement ; « restart macca-example-typescript » au serveur les charge.
    async configureServer() {
      for (const side of sides) await (await context({ ...side, logLevel: 'info' })).watch();
    },
    async closeBundle() {
      await Promise.all(sides.map((side) => build(side)));
    },
  };
}

export default defineConfig({
  root: 'src/page',
  base: './',
  plugins: [svelte(), scripts()],
  build: {
    outDir: '../../web',
    emptyOutDir: true,
    // Des noms qui ne changent pas : le jeu reçoit toujours les fichiers du serveur, sans cache de navigateur à tromper.
    rollupOptions: { output: { entryFileNames: 'assets/page.js', assetFileNames: 'assets/[name][extname]' } },
  },
});
