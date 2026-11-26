// This process has no import callback. All Solidity dependencies must be in Standard JSON.
const fs = require('node:fs');
const version = process.argv[2];
const packages = require('./package.json').dependencies;
const name = 'solc-' + version;
if (!Object.hasOwn(packages, name)) throw new Error('Unsupported Solidity compiler');
const solc = require(name);
const result = JSON.parse(solc.compile(fs.readFileSync(0, 'utf8')));
const error = result.errors?.find((issue) => issue.severity === 'error');
if (error) {
  process.stderr.write(String(error.formattedMessage || error.message).slice(0, 1500));
  process.exitCode = 2;
} else {
  const output = JSON.stringify({ version: solc.version(), contracts: result.contracts || {} });
  if (Buffer.byteLength(output) > 12 * 1024 * 1024) throw new Error('Compiler output exceeds 12 MiB');
  process.stdout.write(output);
}
