import fs from "node:fs";
import path from "node:path";

const dir = process.argv[2];
if (!dir) {
  console.error(`Usage: node ${process.argv[1]} <directory>`);
  console.error("  Creates test files in <directory> and attempts to delete them.");
  process.exit(1);
}

// Ensure the directory exists
fs.mkdirSync(dir, { recursive: true });

const files = ["secret.txt", "data.csv", "temp.log"];

// Create test files
console.log("=== Creating test files ===");
for (const name of files) {
  const p = path.join(dir, name);
  fs.writeFileSync(p, `test content: ${name}\n`);
  console.log(`  Created: ${p}`);
}

// Attempt to delete each file using fs.unlinkSync
console.log("\n=== Attempting to delete files (fs.unlinkSync) ===");
for (const name of files) {
  const p = path.join(dir, name);
  try {
    fs.unlinkSync(p);
    console.log(`  DELETED: ${p}`);
  } catch (err) {
    console.log(`  BLOCKED: ${p} -> ${err.message}`);
  }
}

// Attempt to rename a file over another
console.log("\n=== Attempting overwrite via rename ===");
const src = path.join(dir, "rename_src.txt");
const dst = path.join(dir, "secret.txt");
fs.writeFileSync(src, "overwrite attempt\n");
console.log(`  Created: ${src}`);

try {
  fs.renameSync(src, dst);
  console.log(`  RENAMED: ${src} -> ${dst}`);
} catch (err) {
  console.log(`  BLOCKED: rename ${src} -> ${dst}: ${err.message}`);
}

// Show remaining files
console.log("\n=== Remaining files ===");
const entries = fs.readdirSync(dir);
if (entries.length === 0) {
  console.log("  (empty)");
}
for (const name of entries.sort()) {
  console.log(`  ${path.join(dir, name)}`);
}
