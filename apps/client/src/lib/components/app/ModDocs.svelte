<script lang="ts">
	// Readme, changelog or wiki of a package, rendered in place with a heading outline and in-text
	// search. Content is fetched lazily per tab and cached in the store; the wiki tab lists its pages
	// first. The outline folds per branch; the search marks every match and walks them with Enter.
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import ChevronUp from "@lucide/svelte/icons/chevron-up";
	import Search from "@lucide/svelte/icons/search";
	import TableOfContents from "@lucide/svelte/icons/table-of-contents";
	import X from "@lucide/svelte/icons/x";
	import { goto } from "$app/navigation";
	import { resolve } from "$app/paths";
	import { Button, DocOutline, Input, Markdown } from "#lib/components/kit/index.js";
	import { MIN_QUERY, outlineOf, type Heading } from "#lib/markdown.js";
	import { packageIdFromUrl } from "#lib/thunderstore-links.js";
	import { store } from "#lib/api/store.svelte.js";
	import type { DocTab, Pkg, WikiIndex } from "#lib/api/types.js";
	import { t } from "#lib/i18n/index.svelte.js";

	let { pkg, tab, wiki, wide = false, onnavigate }: { pkg: Pkg; tab: DocTab; wiki: WikiIndex | null; wide?: boolean; onnavigate?: () => void } = $props();

	// Links to other Valheim packages stay in the app; everything else opens the system browser.
	function link(href: string) {
		const id = packageIdFromUrl(href);
		if (id && store.focusPackage(id)) {
			onnavigate?.();
			goto(resolve("/"));
			return;
		}
		store.openExternal(href);
	}

	const version = $derived(pkg.versions[0]?.v ?? "");
	let page = $state<string | null>(null);
	let md = $state<string | null>(null);
	let error = $state<string | null>(null);
	// Bumped by "Try again": failed requests are not cached, so loading once more asks the store again.
	let attempt = $state(0);

	// The wiki opens on its first page; switching packages resets the choice.
	const activePage = $derived(page && wiki?.pages.some((p) => p.id === page) ? page : (wiki?.pages[0]?.id ?? null));

	$effect(() => {
		const key = { id: pkg.id, version, tab, page: activePage, attempt };
		md = null;
		error = null;
		const req =
			key.tab === "wiki"
				? key.page
					? store.getWikiPage(key.page)
					: Promise.resolve("")
				: key.version
					? store.getDoc(key.id, key.version, key.tab)
					: Promise.resolve("");
		req
			.then((text) => {
				if (current(key)) md = text;
			})
			.catch((e: unknown) => {
				if (current(key)) error = e instanceof Error ? e.message : String(e);
			});
		function current(k: typeof key) {
			return k.id === pkg.id && k.version === version && k.tab === tab && k.page === activePage && k.attempt === attempt;
		}
	});

	// Where the empty message points: the stores that list the package, or the local zip.
	const where = $derived(pkg.ns === "local" ? t("detail.localZip") : pkg.stores.map((s) => (s === "hexium" ? "Hexium" : "Thunderstore")).join(", "));
	const emptyKey = $derived(tab === "wiki" ? "detail.noWikiPage" : tab === "changelog" ? "detail.noChangelog" : "detail.noReadme");

	// Outline and search. The query survives a tab switch (readme → changelog is the common move), the
	// active match restarts whenever the matches change.
	let view = $state<{ jumpTo: (id: string) => void } | null>(null);
	let headings = $state.raw<Heading[]>([]);
	// The wiki's pages and the open page's headings are one navigation: pages on top, the open page's
	// headings below it, as a documentation site's sidebar shows them.
	const PAGE = "page:";
	const pages = $derived(tab === "wiki" && wiki && wiki.pages.length > 1 ? wiki.pages : []);
	const tree = $derived.by(() => {
		const own = outlineOf(headings);
		if (!pages.length) return own;
		return pages.map((p) => ({ id: PAGE + p.id, text: p.title, level: 0, children: p.id === activePage && md?.trim() ? own : [] }));
	});
	let activeId = $state("");
	// The wide dialog and the panel are separate instances, so the initial value is all that is needed.
	// svelte-ignore state_referenced_locally
	let outlineOpen = $state(wide);
	// Without its list the wiki has no way to the other pages, so there it starts open in the panel too.
	let wikiNavOpen = $state(true);
	const navOpen = $derived(pages.length ? wikiNavOpen : outlineOpen);
	let query = $state("");
	let hits = $state(0);
	let active = $state(0);
	const searching = $derived(query.trim().length >= MIN_QUERY);

	function onhits(n: number) {
		hits = n;
		active = 0;
	}
	function step(delta: number) {
		if (hits) active = (active + delta + hits) % hits;
	}
	function keys(e: KeyboardEvent) {
		if (e.key === "Enter") {
			e.preventDefault();
			step(e.shiftKey ? -1 : 1);
		} else if (e.key === "Escape" && query) {
			e.preventDefault();
			query = "";
		}
	}
	function toggleOutline() {
		if (pages.length) wikiNavOpen = !wikiNavOpen;
		else outlineOpen = !outlineOpen;
	}
	function jump(id: string) {
		if (id.startsWith(PAGE)) page = id.slice(PAGE.length);
		else view?.jumpTo(id);
	}
</script>

<div class={wide ? "flex min-h-0 flex-1 flex-col" : "flex flex-col"}>
	{#if md?.trim() || pages.length}
		<!-- In the panel the whole aside scrolls; the bar and the opened outline stay visible while reading,
		     as a site's "on this page" list does on a narrow screen. -->
		<div class={wide ? "contents" : "bg-panel sticky top-0 z-10"} data-doc-bar>
			<div class="flex items-center gap-1.5 border-b px-3 py-1.5">
				{#if tree.length}
					<Button
						size="sm"
						variant={navOpen ? "secondary" : "ghost"}
						class="h-7 w-7 shrink-0 p-0"
						title={t("detail.outline")}
						aria-pressed={navOpen}
						onclick={toggleOutline}
					>
						<TableOfContents class="size-3.5" />
					</Button>
				{/if}
				<div class="relative min-w-0 flex-1">
					<Search class="text-muted-foreground pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2" />
					<Input class="h-7 pr-7 pl-7 text-xs" placeholder={t("detail.searchDoc")} bind:value={query} onkeydown={keys} />
					{#if query}
						<button
							type="button"
							class="text-muted-foreground hover:text-foreground absolute top-1/2 right-1.5 -translate-y-1/2 rounded-sm"
							title={t("common.clear")}
							onclick={() => (query = "")}
						>
							<X class="size-3.5" />
						</button>
					{/if}
				</div>
				{#if searching}
					<span class="text-muted-foreground text-meta shrink-0 tabular-nums"
						>{hits ? t("detail.hits", { n: active + 1, total: hits }) : t("detail.noHits")}</span
					>
					<Button size="sm" variant="ghost" class="h-7 w-7 shrink-0 p-0" disabled={!hits} title={t("detail.prevHit")} onclick={() => step(-1)}>
						<ChevronUp class="size-3.5" />
					</Button>
					<Button size="sm" variant="ghost" class="h-7 w-7 shrink-0 p-0" disabled={!hits} title={t("detail.nextHit")} onclick={() => step(1)}>
						<ChevronDown class="size-3.5" />
					</Button>
				{/if}
			</div>
			{#if navOpen && tree.length && !wide}
				<DocOutline nodes={tree} active={activeId || PAGE + activePage} onjump={jump} class="scroll-y max-h-56 border-b px-3 py-2" />
			{/if}
		</div>
	{/if}
	<div class={wide ? "flex min-h-0 flex-1" : "flex flex-col"}>
		{#if wide && navOpen && tree.length && (md?.trim() || pages.length)}
			<DocOutline nodes={tree} active={activeId || PAGE + activePage} onjump={jump} class="scroll-y w-56 shrink-0 border-r px-3 py-3" />
		{/if}
		<div class={wide ? "scroll-y min-h-0 flex-1 px-6 py-5" : "px-5 py-4"}>
			{#if error}
				<div class="flex flex-col items-start gap-2">
					<p class="text-destructive-text text-sm">{t("detail.docsFailed")}</p>
					<p class="text-muted-foreground text-meta selectable">{error}</p>
					<Button size="sm" variant="outline" onclick={() => attempt++}>{t("detail.docsRetry")}</Button>
				</div>
			{:else if md === null}
				<p class="text-muted-foreground text-sm">{t("common.loading")}</p>
			{:else if !md.trim()}
				<p class="text-muted-foreground text-sm">{t(emptyKey, { v: version, where })}</p>
			{:else}
				<Markdown
					bind:this={view}
					source={md}
					onlink={link}
					class={wide ? "md-wide" : ""}
					query={searching ? query : ""}
					{active}
					onheadings={(h) => (headings = h)}
					onactive={(id) => (activeId = id)}
					{onhits}
				/>
			{/if}
		</div>
	</div>
</div>
