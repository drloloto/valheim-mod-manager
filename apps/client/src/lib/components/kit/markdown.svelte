<script lang="ts">
	// Sanitized markdown (see lib/markdown.ts) with heading anchors and in-text search. Links never
	// navigate the WebView: every click on an anchor is handed to `onlink`, broken images are hidden
	// instead of showing a frame. `query` marks its matches; `active` is the match scrolled into view.
	import { tick } from "svelte";
	import { highlight, renderDoc, type Heading } from "#lib/markdown.js";
	import { cn } from "@vmm/ui/utils.js";

	let {
		source,
		onlink,
		class: className,
		query = "",
		active = 0,
		onheadings,
		onhits,
		onactive,
	}: {
		source: string;
		onlink: (href: string) => void;
		class?: string;
		query?: string;
		active?: number;
		onheadings?: (headings: Heading[]) => void;
		onhits?: (count: number) => void;
		/** The heading being read (the last one above the top of the scroll container), as a site's "on this page" list tracks it. */
		onactive?: (id: string) => void;
	} = $props();

	const doc = $derived(renderDoc(source));
	let root = $state<HTMLDivElement | null>(null);
	let marks = $state.raw<HTMLElement[]>([]);

	$effect(() => {
		onheadings?.(doc.headings);
	});

	// Marks follow the HTML and the query; `tick` lets `{@html}` land before the text nodes are split.
	$effect(() => {
		const el = root;
		const q = query;
		void doc.html;
		if (!el) return;
		let stale = false;
		tick().then(() => {
			if (stale) return;
			marks = highlight(el, q);
			onhits?.(marks.length);
		});
		return () => {
			stale = true;
		};
	});

	$effect(() => {
		const mark = marks[active];
		for (const m of marks) m.classList.toggle("md-hit-active", m === mark);
		if (mark) reveal(mark);
		mark?.scrollIntoView({ block: "center" });
	});

	// Scroll spy on the nearest scroll container (the panel itself, or the reading view's content).
	$effect(() => {
		const el = root;
		void doc.html;
		if (!el) return;
		const scroller = el.closest(".scroll-y");
		const target: EventTarget = scroller ?? window;
		let frame = 0;
		const report = () => {
			frame = 0;
			// The reading line: below a bar that sticks to the top of the scroll container, else its top edge.
			const bar = scroller?.querySelector("[data-doc-bar]");
			const top = bar ? bar.getBoundingClientRect().bottom : scroller ? scroller.getBoundingClientRect().top : 0;
			let id = "";
			for (const h of el.querySelectorAll<HTMLElement>("h1[id], h2[id], h3[id], h4[id], h5[id], h6[id]")) {
				// A heading inside a closed <details> has no box; it is not where the reader is.
				if (!h.getClientRects().length) continue;
				if (id && h.getBoundingClientRect().top - top > 24) break;
				id = h.id;
			}
			onactive?.(id);
		};
		const onscroll = () => {
			if (!frame) frame = requestAnimationFrame(report);
		};
		target.addEventListener("scroll", onscroll, { passive: true });
		tick().then(report);
		return () => {
			target.removeEventListener("scroll", onscroll);
			if (frame) cancelAnimationFrame(frame);
		};
	});

	/** Scrolls the heading with this anchor id into view. */
	export function jumpTo(id: string) {
		const target = root?.querySelector<HTMLElement>(`[id="${CSS.escape(id)}"]`);
		if (!target) return;
		reveal(target);
		target.scrollIntoView({ block: "start" });
	}

	// Readmes fold sections into <details>; a heading or match inside a closed one opens it first.
	function reveal(node: HTMLElement) {
		for (let d = node.closest("details"); d && root?.contains(d); d = d.parentElement?.closest("details") ?? null) d.open = true;
	}

	function click(e: MouseEvent) {
		const a = (e.target as HTMLElement | null)?.closest("a");
		if (!a) return;
		e.preventDefault();
		const href = a.getAttribute("href") ?? "";
		if (href.startsWith("#")) {
			jumpTo(decodeURIComponent(href.slice(1)));
			return;
		}
		if (href) onlink(href);
	}

	function hideBroken(e: Event) {
		const img = e.target as HTMLElement | null;
		if (img?.tagName === "IMG") img.style.display = "none";
	}
</script>

<!-- eslint-disable svelte/no-at-html-tags -- renderDoc sanitizes with DOMPurify -->
<div bind:this={root} class={cn("md selectable", className)} onclick={click} onerrorcapture={hideBroken} role="presentation">
	{@html doc.html}
</div>
