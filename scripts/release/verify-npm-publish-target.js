#!/usr/bin/env node
const { spawnSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");

class NpmPublishTargetVerifier {
  constructor(packageRoot) {
    this.packageRoot = path.resolve(packageRoot);
    this.packageJson = JSON.parse(
      fs.readFileSync(path.join(this.packageRoot, "package.json"), "utf8")
    );
    this.packageSpec = `${this.packageJson.name}@${this.packageJson.version}`;
  }

  run() {
    this.verifyPackageMetadata();
    const viewResult = this.viewPackageVersion();
    this.verifyPublishable(viewResult);
    console.log(`npm publish target is available for ${this.packageSpec}`);
  }

  verifyPackageMetadata() {
    for (const field of ["name", "version"]) {
      if (typeof this.packageJson[field] !== "string" || this.packageJson[field].trim() === "") {
        throw new Error(`package.json: ${field} must be a non-empty string`);
      }
    }
  }

  viewPackageVersion() {
    return spawnSync("npm", ["view", this.packageSpec, "version", "--json"], {
      encoding: "utf8"
    });
  }

  verifyPublishable(viewResult) {
    if (viewResult.error) {
      throw new Error(
        `npm command failed while checking ${this.packageSpec}: ${viewResult.error.message}`
      );
    }
    const response = JSON.parse(viewResult.stdout);
    if (viewResult.status === 0 && response === this.packageJson.version) {
      throw new Error(`${this.packageSpec} is already published on npm.`);
    }
    const error = response?.error;
    if (viewResult.status === 1 && error?.code === "E404") {
      if (error.summary === `No match found for version ${this.packageJson.version}`) {
        return;
      }
      if (typeof error.summary === "string" && error.summary.startsWith("Unpublished on ")) {
        console.error(`${this.packageSpec} is not published yet but is reported as Unpublished on npm.`);
        return;
      }
    }
    throw new Error(
      `Could not verify npm publish target for ${this.packageSpec}.\n${viewResult.stderr}`
    );
  }
}

module.exports = { NpmPublishTargetVerifier };
if (require.main === module) {
  new NpmPublishTargetVerifier(process.argv[2] ?? "wrappers/npm").run();
}
