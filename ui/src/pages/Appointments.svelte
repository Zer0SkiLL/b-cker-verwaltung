<script lang="ts">
  // Platzhalter: die Seite „Termine“ folgt mit Aufgabe 9.
  let { year = undefined, id = undefined }: { year?: number; id?: number } = $props();
</script>

<h1 data-year={year} data-id={id}>Termine</h1>
