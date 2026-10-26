<script lang="ts">
	// The heading outline of a rendered document: a tree whose branches fold with a chevron; a click on
	// a heading hands its anchor id to `onjump`; `active` is the heading being read.
	import ChevronRight from "@lucide/svelte/icons/chevron-right";
	import { SvelteSet } from "svelte/reactivity";
	import type { OutlineNode } from "#lib/markdown.js";
	import { cn } from "@vmm/ui/utils.js";

	let { nodes, onjump, active = "", class: className }: { nodes: OutlineNode[]; onjump: (id: string) => void; active?: string; class?: string } = $props();

	const folded = new SvelteSet<string>();
</script>

{#snippet tree(items: OutlineNode[], depth: number)}
	{#each items as node (node.id)}
		{@const open = !folded.has(node.id)}
		<div class="flex h-6 items-center gap-0.5" style:padding-left="{depth * 12}px">
			{#if node.children.length}
				<button
					type="button"
					class="text-muted-foreground hover:text-foreground flex size-4 shrink-0 items-center justify-center rounded-sm"
					aria-expanded={open}
					onclick={() => (open ? folded.add(node.id) : folded.delete(node.id))}
				>
					<ChevronRight class={cn("size-3.5 transition-transform", open && "rotate-90")} />
				</button>
			{:else}
				<span class="size-4 shrink-0"></span>
			{/if}
			<button
				type="button"
				class={cn(
					"hover:text-foreground hover:bg-accent/60 min-w-0 flex-1 truncate rounded-sm px-1 text-left text-[12.5px] leading-6",
					node.id === active ? "text-primary font-medium" : "text-foreground-soft",
				)}
				aria-current={node.id === active ? "location" : undefined}
				title={node.text}
				onclick={() => onjump(node.id)}
			>
				{node.text}
			</button>
		</div>
		{#if node.children.length && open}
			{@render tree(node.children, depth + 1)}
		{/if}
	{/each}
{/snippet}

<nav class={cn("min-w-0", className)}>
	{@render tree(nodes, 0)}
</nav>
