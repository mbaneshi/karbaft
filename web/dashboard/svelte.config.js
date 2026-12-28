import { execFileSync } from "node:child_process";
import adapter from "@sveltejs/adapter-static";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

/**
 * The name of this build, the same for the same commit: SvelteKit would use the
 * time, and the program (which holds the dashboard) would differ on every
 * build. An open dashboard reloads in full after a deploy because the name
 * changed. As crates/server/build.rs: KARB_BUILD, else the commit, else fixed.
 */
function buildName() {
  const given = process.env.KARB_BUILD?.trim();
  if (given) return given;
  try {
    return execFileSync("git", ["rev-parse", "--short=12", "HEAD"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
  } catch {
    return "unnamed";
  }
}

/** @type {import('@sveltejs/kit').Config} */
export default {
  preprocess: vitePreprocess(),
  kit: {
    adapter: adapter({ fallback: "index.html", precompress: true }),
    paths: { base: "/admin" },
    version: { name: buildName() },
  },
};
