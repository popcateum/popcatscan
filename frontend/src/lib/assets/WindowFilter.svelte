<script lang="ts">
  let { value, allValue = '' }: { value: string; allValue?: string } = $props();
</script>

<label>
  Period
  <select name="days" {value}>
    <option value={allValue}>All indexed history</option>
    <option value="1">Last 24 hours</option>
    <option value="7">Last 7 days</option>
    <option value="14">Last 14 days</option>
    <option value="30">Last 30 days</option>
    <option value="90">Last 90 days</option>
    {#if value && value !== allValue && !['1', '7', '14', '30', '90'].includes(value)}<option
        {value}
      >
        Last {value} days
      </option>{/if}
  </select>
</label>
