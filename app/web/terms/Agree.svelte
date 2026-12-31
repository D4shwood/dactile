<script lang="ts">
  // What whoever opens an account confirms: their age and the terms of use.
  // What is done with what they write is told, not agreed to: a text of its
  // own.
  let { on = $bindable(false) }: { on?: boolean } = $props();
</script>

<label class="agree">
  <input type="checkbox" bind:checked={on} required />
  <span>
    18 yaşımı doldurdum ve <a href="/gizlilik#kullanim" target="_blank">kullanım koşullarını</a> kabul ediyorum.
  </span>
</label>
<p>
  Neyi sakladığımız ve kimin görebileceği <a href="/gizlilik" target="_blank">gizlilik metninde</a>.
</p>

<style>
  .agree {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: start;
    gap: 10px;
    font-size: 14px;
    line-height: 1.45;
    color: var(--fg);
    cursor: pointer;
  }
  input {
    width: 18px;
    height: 18px;
    margin: 1px 0 0;
    accent-color: var(--fg);
  }
  p {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: var(--chrome-muted);
  }
  a {
    color: inherit;
  }
</style>
