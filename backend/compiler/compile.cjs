// This process has no import callback. All Solidity dependencies must be in Standard JSON.
const fs = require('node:fs');
const version = process.argv[2];
const catalog = require('./catalog.json');
const build = catalog.builds.find((entry) => entry.version === version);
if (!build) throw new Error('Unsupported Solidity compiler');
const binary = fs.readFileSync(require('node:path').join(__dirname, 'compilers', build.path));
const digest = require('node:crypto').createHash('sha256').update(binary).digest('hex');
if (digest !== build.sha256) throw new Error('Compiler checksum mismatch');
// The current wrapper also adapts the Standard JSON interface of older soljson builds.
const solc = require('solc/wrapper')(require('./compilers/' + build.path));
if (solc.version().split('.Emscripten')[0] !== version) throw new Error('Compiler build mismatch');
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
