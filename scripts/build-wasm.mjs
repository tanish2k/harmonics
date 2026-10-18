// Build harmonics-wasm for wasm32 and copy the module to its consumers.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
execFileSync("cargo", ["build", "-p", "harmonics-wasm", "--target", "wasm32-unknown-unknown", "--release"], {
  cwd: root,
  stdio: "inherit",
});
const built = join(root, "target/wasm32-unknown-unknown/release/harmonics_wasm.wasm");
for (const dest of ["packages/engine/wasm/harmonics.wasm", "apps/site/public/wasm/harmonics.wasm"]) {
  mkdirSync(dirname(join(root, dest)), { recursive: true });
  copyFileSync(built, join(root, dest));
  console.log(`wasm -> ${dest}`);
}
