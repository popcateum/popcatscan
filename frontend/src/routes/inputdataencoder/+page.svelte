<script lang="ts">
  import { AbiCoder, ParamType } from 'ethers/abi';
  import { id, solidityPacked } from 'ethers/hash';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import { parseArgument, errorMessage } from '#lib/contracts/interaction.ts';
  import '#lib/more/devtools/devtools.css';
  type Parameter = { type: string; name: string; value: string };
  let mode = $state('standard'),
    name = $state(''),
    params = $state<Parameter[]>([]),
    error = $state('');
  let result = $state<{ signature: string; data: string } | null>(null);
  const types = [
    'address',
    'bool',
    'string',
    'bytes',
    'bytes32',
    'uint256',
    'uint8',
    'int256',
    'address[]',
    'uint256[]',
  ];
  function clear() {
    result = null;
    error = '';
  }
  function reset() {
    mode = 'standard';
    name = '';
    params = [];
    clear();
  }
  function encode() {
    clear();
    try {
      const fn = name.trim();
      if (mode === 'standard' && fn && !/^[A-Za-z_$][\w$]*$/.test(fn))
        throw Error('Enter a Solidity function name.');
      const definitions = params.map((p) => ParamType.from(p.type.trim()));
      const canonical = definitions.map((p) => p.format('sighash'));
      const values = definitions.map((type, i) => {
        try {
          return parseArgument(type, params[i].value);
        } catch (e) {
          throw Error((params[i].name || 'Parameter ' + (i + 1)) + ' · ' + errorMessage(e));
        }
      });
      const list = '(' + canonical.join(',') + ')';
      const signature = mode === 'packed' ? list : (fn || 'constructor') + list;
      const encoded =
        mode === 'packed'
          ? solidityPacked(canonical, values)
          : AbiCoder.defaultAbiCoder().encode(definitions, values);
      result = {
        signature,
        data: mode === 'standard' && fn ? id(signature).slice(0, 10) + encoded.slice(2) : encoded,
      };
    } catch (e) {
      error = errorMessage(e);
    }
  }
</script>

<ToolFrame
  title="Input Data Encoder"
  subtitle="Beta"
  description="Encode function calls and constructor arguments into EVM calldata."
>
  <section class="more-card dev-panel">
    <form
      oninput={clear}
      onsubmit={(e) => {
        e.preventDefault();
        encode();
      }}
    >
      <div class="dev-radios">
        <strong>Choose Type</strong><label>
          <input type="radio" bind:group={mode} value="standard" /> Standard (ABI)
        </label><label><input type="radio" bind:group={mode} value="packed" /> Packed</label>
      </div>
      {#if mode === 'standard'}<label>
          Function Name<input bind:value={name} placeholder="Insert function name" /><small>
            Leave blank to encode constructor arguments.
          </small>
        </label>{/if}
      <div class="dev-stack">
        <strong>Parameters</strong><datalist id="abi-types">
          {#each types as t}<option value={t}></option>{/each}
        </datalist>
        {#each params as param, i}<div class="param">
            <label>
              Type<input
                aria-label={'Parameter ' + (i + 1) + ' type'}
                list="abi-types"
                bind:value={param.type}
                required
                placeholder="uint256"
              />
            </label>
            <label>Name <input bind:value={param.name} placeholder="Optional" /></label><label>
              Value<input
                aria-label={'Parameter ' + (i + 1) + ' value'}
                bind:value={param.value}
                placeholder="Value or JSON array"
              />
            </label>
            <button
              class="secondary"
              type="button"
              aria-label={'Remove parameter ' + (i + 1)}
              onclick={() => {
                params.splice(i, 1);
                clear();
              }}
            >
              Remove
            </button>
          </div>{/each}
      </div>
      <div class="dev-actions">
        <button
          class="secondary"
          type="button"
          onclick={() => {
            params.push({ type: '', name: '', value: '' });
            clear();
          }}
        >
          + Add Parameter
        </button>
      </div>
      <div class="dev-actions">
        <button class="more-button">Encode</button><button
          type="button"
          class="secondary"
          onclick={reset}
        >
          Reset
        </button>
      </div>
    </form>
    {#if error}<p class="more-error" role="alert">{error}</p>{/if}
  </section>
  <section class="more-card dev-panel">
    <h2>Encoded Result</h2>
    <div class="dev-stack">
      <div>
        Function Signature {#if result}<CopyButton value={result.signature} />{/if}
        <pre class:placeholder={!result}>{result?.signature ?? 'Function signature'}</pre>
      </div>
      <div>
        {mode === 'packed' ? 'Packed Encoding' : 'ABI Encoding'}
        {#if result}<CopyButton value={result.data} label="encoded result" />{/if}
        <pre class:placeholder={!result}>{result?.data ?? 'Encoded data'}</pre>
      </div>
      {#if result}<div class="dev-actions">
          Copy All Parameters <CopyButton
            value={result.signature + '\n' + result.data}
            label="all parameters"
          />
        </div>{/if}
    </div>
  </section>
</ToolFrame>

<style>
  .placeholder {
    color: var(--muted);
  }
  .param {
    display: grid;
    grid-template-columns: 1fr 1fr 1.5fr auto;
    gap: 0.5rem;
    align-items: end;
  }
  @media (max-width: 700px) {
    .param {
      grid-template-columns: 1fr 1fr;
    }
    .param button {
      justify-self: start;
    }
  }
</style>
