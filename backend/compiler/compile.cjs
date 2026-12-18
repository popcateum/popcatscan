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
const soljson = require('./compilers/' + build.path);
const solc = require('solc/wrapper')(soljson);
if (solc.version().split('.Emscripten')[0] !== version) throw new Error('Compiler build mismatch');
// Large inline Standard JSON inputs need compiler-managed storage.
// Preserve the existing wrapper on legacy releases and for small requests.
function compile(input) {
  if (Buffer.byteLength(input) < 1024 * 1024 ||
      version !== '0.8.24+commit.e11b9ed9') {
    return solc.compile(input);
  }
  const size = soljson.lengthBytesUTF8(input) + 1;
  const ptr = soljson._solidity_alloc(size);
  if (!ptr) throw new Error('Compiler allocation failed');
  try {
    soljson.stringToUTF8(input, ptr, size);
    // All sources are inline. No filesystem or network import callback.
    const out = soljson._solidity_compile(ptr, 0, 0);
    if (!out) throw new Error('Empty compiler output');
    return soljson.UTF8ToString(out);
  } finally {
    soljson._solidity_reset();
  }
}
const result = JSON.parse(compile(fs.readFileSync(0, 'utf8')));
const error = result.errors?.find((issue) => issue.severity === 'error');
if (error) {
  process.stderr.write(String(error.formattedMessage || error.message).slice(0, 1500));
  process.exitCode = 2;
} else {
  const output = JSON.stringify({ version: solc.version(), contracts: result.contracts || {} });
  if (Buffer.byteLength(output) > 12 * 1024 * 1024) throw new Error('Compiler output exceeds 12 MiB');
  process.stdout.write(output);
}
