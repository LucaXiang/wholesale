<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "@roxi/routify";

  let navigate = $state((_path: string) => {});

  $effect(() => {
      const unsub = goto.subscribe(fn => {
          if(fn) navigate = fn;
      });
      return unsub;
  });

  onMount(() => {
    navigate("/login");
  });
</script>
