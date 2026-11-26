<script lang="ts">
  import { page } from '$app/state';
  import { untrack } from 'svelte';
  import { Interface, type InterfaceAbi } from 'ethers/abi';
  import { getAddress } from 'ethers/address';
  import { errorMessage } from '#lib/contracts/interaction.ts';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import '#lib/more/devtools/devtools.css';
  const standard = [
    'transfer(address to,uint256 value)',
    'transferFrom(address from,address to,uint256 value)',
    'approve(address spender,uint256 value)',
    'safeTransferFrom(address from,address to,uint256 tokenId)',
    'safeTransferFrom(address from,address to,uint256 tokenId,bytes data)',
    'safeTransferFrom(address from,address to,uint256 id,uint256 amount,bytes data)',
    'setApprovalForAll(address operator,bool approved)',
    'balanceOf(address owner)',
    'allowance(address owner,address spender)',
    'ownerOf(uint256 tokenId)',
    'totalSupply()',
    'name()',
    'symbol()',
    'decimals()',
    'deposit()',
    'withdraw(uint256 amount)',
  ].map((f) => 'function ' + f);
  let input = $state(
      untrack(() => page.url.searchParams.get('data') ?? page.url.searchParams.get('tx') ?? ''),
    ),
    address = $state(untrack(() => page.url.searchParams.get('address') ?? '')),
    custom = $state('');
  let mode = $state(
    untrack(() =>
      page.url.searchParams.has('address')
        ? 'address'
        : page.url.searchParams.has('data')
          ? 'raw'
          : 'tx',
    ),
  );
  const modes = [
    ['tx', 'from Transaction'],
    ['address', 'from Address'],
    ['abi', 'from ABI'],
    ['raw', 'without ABI'],
  ];
  let busy = $state(false),
    error = $state(''),
    output = $state<{
      source: string;
      signature: string;
      selector: string;
      args: { name: string; type: string; value: string }[];
    } | null>(null);
  async function decode() {
    output = null;
    error = '';
    busy = true;
    try {
      let data = input.trim(),
        target = mode === 'address' ? address.trim() : '';
      if (mode === 'tx') {
        if (!/^0x[\da-f]{64}$/i.test(data)) throw Error('Enter a 32-byte transaction hash.');
        const res = await fetch('/inputdatadecoder/transaction?hash=' + data);
        if (!res.ok) throw Error('Transaction hash not found in indexed history.');
        const tx = await res.json();
        data = tx.input;
        target ||= tx.to ?? '';
      }
      if (!/^0x(?:[a-f\d]{2}){4,}$/i.test(data))
        throw Error('Enter a transaction hash or calldata containing a four-byte selector.');
      const interfaces: { source: string; abi: InterfaceAbi }[] = [];
      if (mode === 'abi') {
        const text = custom.trim();
        interfaces.push({
          source: 'Provided ABI',
          abi: text.startsWith('[')
            ? JSON.parse(text)
            : [text.startsWith('function ') ? text : 'function ' + text],
        });
      } else {
        if (target) {
          getAddress(target);
          for (const proxy of [false, true]) {
            const res = await fetch('/address/' + target + '/contract-interface?proxy=' + proxy);
            if (res.ok)
              interfaces.push({
                source: proxy ? 'Verified implementation ABI' : 'Verified contract ABI',
                abi: (await res.json()).abi,
              });
            else if (![404, 409].includes(res.status))
              throw Error('The verified contract interface is currently unavailable.');
          }
        }
        interfaces.push({ source: 'Standard function signature', abi: standard });
      }
      for (const candidate of interfaces) {
        const iface = new Interface(candidate.abi);
        const fn = iface.getFunction(data.slice(0, 10));
        if (!fn) continue;
        const args = iface.decodeFunctionData(fn, data);
        const argsOut = fn.inputs.map((p, i) => ({
          name: p.name || 'Argument ' + (i + 1),
          type: p.format('sighash'),
          value:
            typeof args[i] === 'object'
              ? JSON.stringify(args[i], (_, v) => (typeof v === 'bigint' ? v.toString() : v))
              : String(args[i]),
        }));
        output = {
          source: candidate.source,
          signature: fn.format('sighash'),
          selector: fn.selector,
          args: argsOut,
        };
        break;
      }
      if (!output && mode === 'raw') {
        const words = data.slice(10).match(/.{1,64}/g) ?? [];
        output = {
          signature: 'Unknown function',
          selector: data.slice(0, 10),
          source: 'Raw calldata words',
          args: words.map((word, i) => ({
            name: 'Word ' + i,
            type: word.length === 64 ? 'bytes32' : 'bytes',
            value: '0x' + word,
          })),
        };
      }
      if (!output)
        throw Error(
          'No matching function signature. Enter the contract address or provide its function ABI.',
        );
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }
</script>

<ToolFrame
  title="Input Data Decoder"
  description="Decode transaction calldata using a verified contract ABI or a function signature."
>
  <section class="more-card dev-panel">
    <form
      oninput={() => {
        error = '';
        output = null;
      }}
      onsubmit={(e) => {
        e.preventDefault();
        void decode();
      }}
    >
      <div class="dev-radios">
        <strong>Choose option</strong>{#each modes as [value, label]}<label>
            <input type="radio" disabled={busy} bind:group={mode} {value} />{label}
          </label>{/each}
      </div>
      {#if mode === 'address'}<label>
          Contract Address<input required disabled={busy} bind:value={address} placeholder="0x…" />
        </label>{/if}
      <label>
        {mode === 'tx' ? 'Txn Hash' : 'Input Data'}<textarea
          class="mono"
          required
          disabled={busy}
          bind:value={input}
          placeholder={mode === 'tx' ? 'Transaction Hash' : '0x…'}></textarea>
      </label>
      {#if mode === 'abi'}<label>
          ABI or function signature<textarea
            required
            disabled={busy}
            class="mono"
            bind:value={custom}
            placeholder="transfer(address,uint256)"></textarea>
        </label>{/if}
      <div class="dev-actions">
        <button class="more-button" disabled={busy}>
          {busy ? 'Decoding…' : 'Decode Input Data'}
        </button>
      </div>
    </form>
    {#if error}<p class="more-error" role="alert">{error}</p>{/if}
  </section>
  {#if output}<section class="more-card dev-panel">
      <h2>Decoded Input Data</h2>
      <p class="mono">{output.signature}</p>
      <p class="more-muted">{output.selector} · {output.source}</p>
      {#if output.args.length}<div class="scroll">
          <table class="more-table">
            <thead><tr><th>Name</th><th>Type</th><th>Value</th></tr></thead><tbody>
              {#each output.args as arg}<tr>
                  <td>{arg.name}</td><td>{arg.type}</td><td class="mono">{arg.value}</td>
                </tr>{/each}
            </tbody>
          </table>
        </div>{:else}<p>This function takes no arguments.</p>{/if}
    </section>{/if}
</ToolFrame>

<style>
  .scroll {
    overflow: auto;
  }
  td {
    overflow-wrap: anywhere;
  }
</style>
