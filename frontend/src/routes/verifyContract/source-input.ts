const maxInput = 4 * 1024 * 1024;
export const formats = [
  ['single', 'Solidity (Single file)'],
  ['multi', 'Solidity (Multi-Part files)'],
  ['json', 'Solidity (Standard JSON Input)'],
] as const;
export const evmVersions = [
  'homestead',
  'tangerineWhistle',
  'spuriousDragon',
  'byzantium',
  'constantinople',
  'petersburg',
  'istanbul',
  'berlin',
  'london',
  'paris',
  'shanghai',
  'cancun',
  'prague',
  'osaka',
] as const;

export class SourceInputError extends Error {
  constructor(
    message: string,
    readonly status = 400,
  ) {
    super(message);
  }
}
function checkSize(size: number) {
  if (size > maxInput) throw new SourceInputError('The source input exceeds 4 MiB.', 413);
}

export async function sourceInput(
  form: FormData,
  mode: string,
  contract: string,
): Promise<unknown> {
  if (mode === 'json') {
    const file = form.get('file');
    const pasted = String(form.get('input') ?? '').trim();
    const uploaded = file instanceof File && file.size > 0;
    if (uploaded && pasted) throw new SourceInputError('Upload a JSON file or paste its contents.');
    checkSize(uploaded ? file.size : new TextEncoder().encode(pasted).length);
    try {
      return JSON.parse(uploaded ? await file.text() : pasted);
    } catch {
      throw new SourceInputError(
        'Supply a valid Solidity Standard JSON input file or paste its JSON.',
      );
    }
  }
  if (mode !== 'single' && mode !== 'multi')
    throw new SourceInputError('Choose a supported compiler type.');
  const colon = contract.lastIndexOf(':');
  if (colon <= 0 || !/^[A-Za-z_$][A-Za-z\d_$]*$/.test(contract.slice(colon + 1)))
    throw new SourceInputError(
      'Enter the original source unit and contract name, for example contracts/Token.sol:Token.',
    );
  const target = contract.slice(0, colon);
  const runs = String(form.get('runs') ?? '200');
  if (!/^\d+$/.test(runs) || Number(runs) > 0xffffffff)
    throw new SourceInputError('Optimizer runs must be a whole number from 0 to 4294967295.');
  const optimization = String(form.get('optimizer') ?? 'off');
  const evm = String(form.get('evm') ?? '');
  if (!['off', 'on'].includes(optimization) || (evm && !evmVersions.some((v) => v === evm)))
    throw new SourceInputError('Choose a supported compiler setting.');
  const settings = {
    optimizer: { enabled: optimization === 'on', runs: Number(runs) },
    ...(evm ? { evmVersion: evm } : {}),
  };
  const files = form.getAll('sourceFile').filter((v): v is File => v instanceof File && !!v.name);
  const paths = form.getAll('sourcePath').map(String);
  const pasted = String(form.get('sourceText') ?? '');
  checkSize(files.reduce((all, f) => all + f.size, 0) + new TextEncoder().encode(pasted).length);
  const sources: Record<string, { content: string }> = Object.create(null);
  if (mode === 'single') {
    if (files.length > 1 || (files.length && pasted.trim()))
      throw new SourceInputError('Upload one Solidity file or paste the contract source.');
    const content = files.length ? await files[0].text() : pasted;
    if (!content.trim()) throw new SourceInputError('Provide the Solidity source code.');
    sources[target] = { content };
  } else {
    if (!files.length || paths.length !== files.length)
      throw new SourceInputError('Add Solidity source files with their original source paths.');
    for (const [i, file] of files.entries()) {
      const path = paths[i];
      if (
        !path.trim() ||
        path !== path.trim() ||
        /[\u0000-\u001f\u007f]/u.test(path) ||
        path.length > 1024
      )
        throw new SourceInputError('Enter the original source path for each file.');
      if (Object.hasOwn(sources, path))
        throw new SourceInputError(
          'Each source path must be unique. Check the paths of files with matching names.',
        );
      sources[path] = { content: await file.text() };
    }
    if (!Object.hasOwn(sources, target))
      throw new SourceInputError(
        'The contract target must match one of the uploaded source paths exactly.',
      );
  }
  return { language: 'Solidity', sources, settings };
}
