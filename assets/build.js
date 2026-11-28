import * as esbuild from "esbuild";
import { writeFileSync, rmSync } from "node:fs";
import { basename } from "node:path";
import { compressPlugin } from "@liber-ufpe/esbuild-plugin-compress";

const manifest = {
  name: "manifest",
  setup(build) {
    build.onEnd((result) => {
      if (result.errors.length) return;
      const lines = Object.entries(result.metafile.outputs)
        .filter(([, meta]) => meta.entryPoint)
        .map(([out, meta]) => `${basename(meta.entryPoint)} ${basename(out)}`);
      writeFileSync("dist/manifest.txt", lines.join("\n") + "\n");
    });
  },
};

const config = {
  entryPoints: ["src/app.js", "src/app.css"],
  entryNames: "[name]-[hash]",
  outdir: "dist",
  bundle: true,
  minify: true,
  metafile: true,
  plugins: [compressPlugin({ gzip: true, brotli: true, zstd: false }), manifest],
};

rmSync("dist", { recursive: true, force: true });

if (process.argv.includes("--watch")) {
  const ctx = await esbuild.context({ ...config, minify: false });
  await ctx.watch();
  console.log("watching assets...");
} else {
  const result = await esbuild.build(config);
  for (const [file, meta] of Object.entries(result.metafile.outputs)) {
    console.log(`  ${file}  ${meta.bytes} bytes`);
  }
}
