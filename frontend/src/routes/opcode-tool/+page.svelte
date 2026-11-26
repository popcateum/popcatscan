<script lang="ts">
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import { disassemble } from '#lib/more/devtools/opcodes.ts';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import '#lib/more/devtools/devtools.css';
  let input = $state(''),
    result = $state(''),
    error = $state('');
  function convert() {
    error = '';
    try {
      result = disassemble(input);
    } catch (e) {
      error = (e as Error).message;
      result = '';
    }
  }
</script>

<ToolFrame
  title="Bytecode to Opcode Disassembler"
  description="Decode EVM contract bytecode into instructions and byte offsets."
>
  <section class="more-card dev-panel">
    <form
      onsubmit={(e) => {
        e.preventDefault();
        convert();
      }}
    >
      <label>
        Enter Contract Bytecode<textarea
          class="mono"
          required
          placeholder="Enter contract bytecode (0x…)"
          bind:value={input}
          oninput={() => {
            result = '';
            error = '';
          }}></textarea>
      </label>
      <div class="dev-actions"><button class="more-button">Decompile Bytecode</button></div>
    </form>
    {#if error}<p class="more-error" role="alert">{error}</p>{/if}
    {#if result}<h2>Opcodes <CopyButton value={result} label="opcodes" /></h2>
      <pre>{result}</pre>{/if}
  </section>
</ToolFrame>
