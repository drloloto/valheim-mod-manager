// Thunderstore markdown (readme, changelog, wiki) → sanitized HTML for `{@html}`, plus the heading outline
// and in-text search the doc viewer builds on.
// marked renders, DOMPurify strips everything that could run or navigate: scripts, event handlers,
// iframes, javascript: URLs. Images and links are kept but only over http(s); links are opened by the
// Markdown component through `openExternal`, never by the WebView itself.
import DOMPurify from "dompurify";
import { marked, type Tokens } from "marked";

export interface Heading {
	/** The anchor id the heading element carries (GitHub-style slug, unique per document). */
	id: string;
	text: string;
	level: number;
}

export interface OutlineNode extends Heading {
	children: OutlineNode[];
}

const ALLOWED_SCHEME = /^(https?:|mailto:|#)/i;
const ENTITIES: Record<string, string> = { "&amp;": "&", "&lt;": "<", "&gt;": ">", "&quot;": '"', "&#39;": "'" };

// The headings of the document being parsed; `marked.parse` is synchronous, so one collector suffices.
let collector: { headings: Heading[]; seen: Map<string, number>; level: number } | null = null;

// Changelogs often mark a version with a paragraph of bold text ("**1.2.0**") instead of a heading. Such
// a paragraph, short enough to be a title, becomes a heading one level below the last real one.
const PSEUDO_MAX = 80;

function headingHtml(inner: string, depth: number): string {
	const text = plainText(inner);
	let id = slugify(text) || "section";
	if (collector) {
		const n = collector.seen.get(id) ?? 0;
		collector.seen.set(id, n + 1);
		if (n) id = `${id}-${n}`;
		collector.headings.push({ id, text, level: depth });
	}
	return `<h${depth} id="${id}">${inner}</h${depth}>\n`;
}

function slugify(text: string): string {
	return text
		.toLowerCase()
		.trim()
		.replace(/[^\p{L}\p{N}\s_-]/gu, "")
		.replace(/\s+/g, "-");
}

function plainText(html: string): string {
	return html
		.replace(/<[^>]+>/g, "")
		.replace(/&(amp|lt|gt|quot|#39);/g, (m) => ENTITIES[m] ?? m)
		.trim();
}

let hooked = false;
function hook() {
	if (hooked) return;
	hooked = true;
	marked.use({
		gfm: true,
		breaks: false,
		renderer: {
			heading({ tokens, depth }: Tokens.Heading) {
				const inner = this.parser.parseInline(tokens);
				// An empty heading ("#" alone) is used as a divider: it draws a rule, not an untitled section.
				if (!plainText(inner)) return "<hr>\n";
				if (collector) collector.level = depth;
				return headingHtml(inner, depth);
			},
			paragraph({ tokens }: Tokens.Paragraph) {
				const inner = this.parser.parseInline(tokens);
				const own = tokens.filter((t) => !(t.type === "text" && !t.raw.trim()));
				if (own.length === 1 && own[0].type === "strong") {
					const text = plainText(inner);
					if (text && text.length <= PSEUDO_MAX) return headingHtml(inner, collector?.level ? Math.min(collector.level + 1, 6) : 3);
				}
				return `<p>${inner}</p>\n`;
			},
		},
	});
	DOMPurify.addHook("uponSanitizeAttribute", (_node, data) => {
		if (data.attrName === "href" || data.attrName === "src") {
			const v = data.attrValue.trim();
			if (v && !ALLOWED_SCHEME.test(v)) data.keepAttr = false;
		}
	});
	DOMPurify.addHook("afterSanitizeAttributes", (node) => {
		if (node.nodeName === "IMG") node.setAttribute("loading", "lazy");
	});
}

/** Sanitized HTML plus the headings in document order (their ids are the anchors in the HTML). */
export function renderDoc(source: string): { html: string; headings: Heading[] } {
	hook();
	collector = { headings: [], seen: new Map(), level: 0 };
	const html = marked.parse(source, { async: false });
	const headings = collector.headings;
	collector = null;
	return {
		html: DOMPurify.sanitize(html, {
			USE_PROFILES: { html: true },
			FORBID_TAGS: ["style", "form", "input", "button", "iframe", "object", "embed"],
		}),
		headings,
	};
}

export function renderMarkdown(source: string): string {
	return renderDoc(source).html;
}

/** Headings as a tree: a heading nests under the nearest previous one with a smaller level. */
export function outlineOf(headings: Heading[]): OutlineNode[] {
	const root: OutlineNode[] = [];
	const stack: OutlineNode[] = [];
	for (const h of headings) {
		const node: OutlineNode = { ...h, children: [] };
		while (stack.length && stack[stack.length - 1].level >= h.level) stack.pop();
		(stack.length ? stack[stack.length - 1].children : root).push(node);
		stack.push(node);
	}
	return root;
}

/** Shorter than this, a query highlights nothing: one letter would paint the whole page. */
export const MIN_QUERY = 2;

/** Removes the marks `highlight` added and merges the text nodes back. */
export function clearHighlights(root: HTMLElement): void {
	for (const mark of Array.from(root.querySelectorAll("mark.md-hit"))) {
		const parent = mark.parentNode;
		if (!parent) continue;
		parent.replaceChild(root.ownerDocument.createTextNode(mark.textContent ?? ""), mark);
		parent.normalize();
	}
}

/**
 * Wraps every case-insensitive occurrence of `query` in the rendered text in `<mark class="md-hit">` and
 * returns the marks in document order. Previous marks are removed first; markup and attributes are
 * never touched, only text nodes are split.
 */
export function highlight(root: HTMLElement, query: string): HTMLElement[] {
	clearHighlights(root);
	const q = query.trim().toLowerCase();
	if (q.length < MIN_QUERY) return [];
	const doc = root.ownerDocument;
	const walker = doc.createTreeWalker(root, NodeFilter.SHOW_TEXT);
	const nodes: Text[] = [];
	for (let n = walker.nextNode(); n; n = walker.nextNode()) {
		if ((n as Text).data.toLowerCase().includes(q)) nodes.push(n as Text);
	}
	const marks: HTMLElement[] = [];
	for (const node of nodes) {
		const text = node.data.toLowerCase();
		const starts: number[] = [];
		for (let i = text.indexOf(q); i >= 0; i = text.indexOf(q, i + q.length)) starts.push(i);
		// Split from the end so the earlier offsets stay valid.
		const own: HTMLElement[] = [];
		for (let k = starts.length - 1; k >= 0; k--) {
			const hit = node.splitText(starts[k]);
			hit.splitText(q.length);
			const mark = doc.createElement("mark");
			mark.className = "md-hit";
			hit.parentNode?.replaceChild(mark, hit);
			mark.appendChild(hit);
			own.push(mark);
		}
		own.reverse();
		marks.push(...own);
	}
	return marks;
}
