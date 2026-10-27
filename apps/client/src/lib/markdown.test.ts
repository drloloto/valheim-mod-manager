// @vitest-environment jsdom
import { describe, expect, it } from "vite-plus/test";
import { highlight, outlineOf, renderDoc, renderMarkdown } from "./markdown";

describe("renderMarkdown", () => {
	it("renders GitHub-flavored markdown", () => {
		const html = renderMarkdown("# Title\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n- [x] done\n\n`code`");
		expect(html).toContain("<h1>Title</h1>");
		expect(html).toContain("<table>");
		expect(html).toContain("<code>code</code>");
	});

	it("strips scripts, handlers and non-http urls, keeps https images and links", () => {
		const html = renderMarkdown(
			[
				"<script>alert(1)</script>",
				'<img src="https://example.com/a.png" onerror="alert(1)">',
				'<img src="javascript:alert(1)">',
				'<a href="javascript:alert(1)">x</a>',
				"[ok](https://example.com)",
				'<iframe src="https://example.com"></iframe>',
			].join("\n\n"),
		);
		expect(html).not.toContain("<script");
		expect(html).not.toContain("onerror");
		expect(html).not.toContain("javascript:");
		expect(html).not.toContain("<iframe");
		expect(html).toContain('src="https://example.com/a.png"');
		expect(html).toContain('href="https://example.com"');
		expect(html).toContain('loading="lazy"');
	});
});

describe("renderDoc", () => {
	it("gives headings unique GitHub-style anchors and lists them in order", () => {
		const { html, headings } = renderDoc("# Hello World!\n\n## Setup (Steam)\n\n## Setup (Steam)\n\n### Sub *item*\n");
		expect(headings).toEqual([
			{ id: "hello-world", text: "Hello World!", level: 1 },
			{ id: "setup-steam", text: "Setup (Steam)", level: 2 },
			{ id: "setup-steam-1", text: "Setup (Steam)", level: 2 },
			{ id: "sub-item", text: "Sub item", level: 3 },
		]);
		expect(html).toContain('<h1 id="hello-world">Hello World!</h1>');
		expect(html).toContain('<h2 id="setup-steam-1">');
		expect(html).toContain('<h3 id="sub-item">Sub <em>item</em></h3>');
	});

	it("does not leak headings between documents", () => {
		renderDoc("# One");
		expect(renderDoc("text only").headings).toEqual([]);
	});
});

describe("outlineOf", () => {
	it("nests each heading under the nearest previous one with a smaller level", () => {
		const tree = outlineOf([
			{ id: "a", text: "A", level: 1 },
			{ id: "b", text: "B", level: 3 },
			{ id: "c", text: "C", level: 2 },
			{ id: "d", text: "D", level: 1 },
		]);
		expect(tree.map((n) => n.id)).toEqual(["a", "d"]);
		expect(tree[0].children.map((n) => n.id)).toEqual(["b", "c"]);
		expect(tree[0].children[1].children).toEqual([]);
	});
});

describe("highlight", () => {
	function mount(html: string) {
		const el = document.createElement("div");
		el.innerHTML = html;
		document.body.appendChild(el);
		return el;
	}

	it("marks every case-insensitive match in document order and leaves markup alone", () => {
		const el = mount('<p>Patched the <b>patch</b> notes; unpatched.</p><h2 id="patch">Patch</h2>');
		const marks = highlight(el, "patch");
		expect(marks).toHaveLength(4);
		expect(marks.map((m) => m.textContent)).toEqual(["Patch", "patch", "patch", "Patch"]);
		expect(el.querySelector("b")?.innerHTML).toBe('<mark class="md-hit">patch</mark>');
		expect(el.querySelector("h2")?.id).toBe("patch");
		expect(el.textContent).toBe("Patched the patch notes; unpatched.Patch");
	});

	it("replaces earlier marks and clears below the minimum length", () => {
		const el = mount("<p>aa bb aa</p>");
		expect(highlight(el, "aa")).toHaveLength(2);
		expect(highlight(el, "bb")).toHaveLength(1);
		expect(el.querySelectorAll("mark")).toHaveLength(1);
		expect(highlight(el, "b")).toHaveLength(0);
		expect(el.querySelectorAll("mark")).toHaveLength(0);
		expect(el.querySelector("p")?.childNodes).toHaveLength(1);
	});
});

describe("headings as authors write them", () => {
	it("takes a paragraph of bold text as a heading one level below the last real one", () => {
		const doc = renderDoc("**0.15.3**\n* fix\n\n**0.15.2**\n* other\n\n## Version 0.11.5\n\n**Changes:**\n\nA **bold** word in a sentence.");
		expect(doc.headings.map((h) => [h.text, h.level])).toEqual([
			["0.15.3", 3],
			["0.15.2", 3],
			["Version 0.11.5", 2],
			["Changes:", 3],
		]);
		expect(doc.html).toContain('<h3 id="0153"><strong>0.15.3</strong></h3>');
		expect(doc.html).toContain("<p>A <strong>bold</strong> word in a sentence.</p>");
	});

	it("draws an empty heading as a rule and leaves it out of the outline", () => {
		const doc = renderDoc("# What\n\n#\n\n## Incompatible");
		expect(doc.html).toContain("<hr>");
		expect(outlineOf(doc.headings).map((n) => [n.text, n.children.map((c) => c.text)])).toEqual([["What", ["Incompatible"]]]);
	});
});
