<script lang="ts">
  import logo from './mark.webp';
  let { size = 22 }: { size?: number } = $props();
</script>
<img src={logo} width={size} height={size} alt="" draggable="false" />
<style>img { flex: none; }</style>
