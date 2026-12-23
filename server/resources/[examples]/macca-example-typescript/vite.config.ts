import { build, context, type BuildOptions } from 'esbuild';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig, type Plugin } from 'vite';

/** The scripts of the game and of the server: one file per side, at the root of the resource. */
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
    // "npm run dev": built again at every change; "restart macca-example-typescript" on the server loads them.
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
    // Names that do not change: the game always gets the files of the server, with no browser cache to fool.
    rollupOptions: { output: { entryFileNames: 'assets/page.js', assetFileNames: 'assets/[name][extname]' } },
  },
});
