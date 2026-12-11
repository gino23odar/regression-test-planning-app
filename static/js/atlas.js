(() => {
    "use strict";
    const root = document.getElementById("atlas");
    if (!root) return;
    const $ = (id) => document.getElementById(`atlas-${id}`);
    const svg = $("graph"), world = $("world"), canvas = $("canvas");
    const edgeLayer = $("edges"), nodeLayer = $("nodes"), tooltip = $("tooltip");
    const NS = "http://www.w3.org/2000/svg";
    const W = 960, H = 600, LIMIT = 300, EDGE_LIMIT = 3000;
    let nodes = [], edges = [], byKey = new Map(), initial = [];
    let view = { x: 0, y: 0, scale: 1 }, drag = null;
    const clamp = (x, lo, hi) => Math.max(lo, Math.min(hi, x));
    function el(tag, attrs = {}) {
        const item = document.createElementNS(NS, tag);
        for (const [key, value] of Object.entries(attrs)) item.setAttribute(key, String(value));
        return item;
    }
    function message(text) { $("message").textContent = text; $("message").hidden = !text; }
    function radius(n) { return n.kind === "requirement" ? 7 : 4.5; }
    function transform() {
        world.setAttribute("transform", `translate(${view.x} ${view.y}) scale(${view.scale})`);
        $("zoom").textContent = `${Math.round(view.scale * 100)}%`;
    }
    function point(event) {
        const p = svg.createSVGPoint(); p.x = event.clientX; p.y = event.clientY;
        return p.matrixTransform(svg.getScreenCTM().inverse());
    }
    function zoom(factor, x = W / 2, y = H / 2) {
        const next = clamp(view.scale * factor, .15, 5);
        const ratio = next / view.scale;
        view.x = x - (x - view.x) * ratio;
        view.y = y - (y - view.y) * ratio;
        view.scale = next; transform(); hideTooltip();
    }
    function fit() {
        if (!nodes.length) return;
        const minX = Math.min(...nodes.map(n => n.x)) - 42;
        const maxX = Math.max(...nodes.map(n => n.x)) + 42;
        const minY = Math.min(...nodes.map(n => n.y)) - 42;
        const maxY = Math.max(...nodes.map(n => n.y)) + 42;
        const scale = clamp(Math.min((W - 36) / (maxX - minX), (H - 36) / (maxY - minY)), .15, 1.5);
        view = { scale, x: W / 2 - (minX + maxX) * scale / 2, y: H / 2 - (minY + maxY) * scale / 2 };
        transform(); hideTooltip();
    }
    // Deterministic initial placement and bounded repulsion, spring attraction and centering.
    function layout() {
        const spread = Math.max(24, Math.sqrt(nodes.length) * 15);
        const distance = nodes.length < 30 ? 130 : 75;
        nodes.forEach((n, i) => {
            const a = i * 2.399963229728653, r = spread * Math.sqrt(i + 1) / Math.sqrt(nodes.length);
            n.x = W / 2 + Math.cos(a) * r; n.y = H / 2 + Math.sin(a) * r;
            n.vx = 0; n.vy = 0;
        });
        for (let step = 0; step < 130; step++) {
            const cooling = 1 - .85 * step / 130;
            for (let i = 0; i < nodes.length; i++) {
                const a = nodes[i];
                for (let j = i + 1; j < nodes.length; j++) {
                    const b = nodes[j], dx = b.x - a.x, dy = b.y - a.y;
                    const d = Math.max(1, Math.hypot(dx, dy));
                    const force = Math.min(12, 4100 / (d * d));
                    a.vx -= force * dx / d; a.vy -= force * dy / d;
                    b.vx += force * dx / d; b.vy += force * dy / d;
                }
            }
            for (const e of edges) {
                const a = e.a, b = e.b, dx = b.x - a.x, dy = b.y - a.y;
                const d = Math.max(1, Math.hypot(dx, dy));
                const force = clamp((d - distance) * .035, -8, 8);
                a.vx += force * dx / d; a.vy += force * dy / d;
                b.vx -= force * dx / d; b.vy -= force * dy / d;
            }
            for (const n of nodes) {
                n.vx = (n.vx + (W / 2 - n.x) * .008) * .72;
                n.vy = (n.vy + (H / 2 - n.y) * .008) * .72;
                n.x += clamp(n.vx, -16, 16) * cooling;
                n.y += clamp(n.vy, -16, 16) * cooling;
            }
        }
        initial = nodes.map(n => ({ x: n.x, y: n.y }));
    }
    function draw() {
        for (const n of nodes) n.element.setAttribute("transform", `translate(${n.x} ${n.y})`);
        for (const e of edges) {
            const a = e.a, b = e.b, dx = b.x - a.x, dy = b.y - a.y;
            const d = Math.max(1, Math.hypot(dx, dy)), ux = dx / d, uy = dy / d;
            const start = radius(a) + 1, end = radius(b) + (e.kind === "dependency" ? 4 : 1);
            const bend = e.reverse ? 23 : 0;
            e.element.setAttribute("d", `M ${a.x + ux * start} ${a.y + uy * start} Q ${(a.x+b.x)/2-uy*bend} ${(a.y+b.y)/2+ux*bend} ${b.x-ux*end} ${b.y-uy*end}`);
        }
    }
    function hideTooltip() { tooltip.hidden = true; }
    function showTooltip(n) {
        tooltip.textContent = `${n.code} — ${n.title}`;
        tooltip.hidden = false;
        const box = canvas.getBoundingClientRect(), anchor = n.element.getBoundingClientRect();
        tooltip.style.left = `${clamp(anchor.left + anchor.width / 2 - box.left + 12, 4, Math.max(4, box.width-tooltip.offsetWidth-4))}px`;
        tooltip.style.top = `${clamp(anchor.top - box.top - tooltip.offsetHeight - 5, 4, Math.max(4, box.height-tooltip.offsetHeight-4))}px`;
    }
    function renderGraph() {
        const pairs = new Set(edges.filter(e => e.kind === "dependency").map(e => `${e.source}|${e.target}`));
        for (const e of edges) {
            e.reverse = e.kind === "dependency" && pairs.has(`${e.target}|${e.source}`);
            e.element = el("path", { class: `atlas-edge ${e.kind}`, "data-source": e.source, "data-target": e.target, "data-kind": e.kind });
            if (e.kind === "dependency") e.element.setAttribute("marker-end", "url(#atlas-arrow)");
            edgeLayer.append(e.element);
        }
        for (const n of nodes) {
            const classes = `atlas-node ${n.kind}${n.covered === false ? " gap" : ""}`;
            const g = el("g", { class: classes, tabindex: 0, role: "img", "aria-label": `${n.kind}: ${n.code} — ${n.title}`, "data-key": n.key });
            g.append(el("circle", { class: "atlas-hit", r: 16 }), el("circle", { class: "atlas-core", r: radius(n) }));
            const label = el("text", { y: radius(n) + 14 });
            label.textContent = n.code.length > 18 ? `${n.code.slice(0, 17)}…` : n.code;
            g.append(label); n.element = g; nodeLayer.append(g);
            g.addEventListener("pointerenter", () => { if (!drag) showTooltip(n); });
            g.addEventListener("pointerleave", hideTooltip);
            g.addEventListener("focus", () => showTooltip(n));
            g.addEventListener("blur", hideTooltip);
            g.addEventListener("pointerdown", event => startDrag(event, n));
        }
        layout(); draw(); fit();
    }
    function startDrag(event, node = null) {
        if (event.button !== 0 || drag) return;
        event.stopPropagation(); hideTooltip();
        const p = point(event);
        drag = { node, pointer: event.pointerId, x: p.x, y: p.y };
        svg.setPointerCapture(event.pointerId);
    }
    svg.addEventListener("pointerdown", event => startDrag(event));
    svg.addEventListener("pointermove", event => {
        if (!drag || event.pointerId !== drag.pointer) return;
        const p = point(event), dx = p.x-drag.x, dy = p.y-drag.y;
        if (drag.node) { drag.node.x += dx/view.scale; drag.node.y += dy/view.scale; draw(); }
        else { view.x += dx; view.y += dy; transform(); }
        drag.x = p.x; drag.y = p.y;
    });
    for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) svg.addEventListener(type, () => { drag = null; });
    svg.addEventListener("wheel", event => {
        if (canvas.hidden) return;
        event.preventDefault(); const p = point(event); zoom(event.deltaY < 0 ? 1.12 : 1/1.12, p.x, p.y);
    }, { passive: false });
    svg.addEventListener("keydown", event => {
        if (event.target !== svg) return;
        const delta = { ArrowLeft: [30,0], ArrowRight: [-30,0], ArrowUp: [0,30], ArrowDown: [0,-30] }[event.key];
        if (delta) { event.preventDefault(); view.x += delta[0]; view.y += delta[1]; transform(); }
        else if (["+", "=", "-"].includes(event.key)) { event.preventDefault(); zoom(event.key === "-" ? 1/1.2 : 1.2); }
    });
    $("fit").addEventListener("click", fit);
    $("plus").addEventListener("click", () => zoom(1.2));
    $("minus").addEventListener("click", () => zoom(1/1.2));
    $("reset").addEventListener("click", () => { nodes.forEach((n,i) => Object.assign(n, initial[i])); draw(); fit(); });
    function renderList() {
        const records = document.createDocumentFragment(), links = document.createDocumentFragment();
        for (const n of nodes) {
            const li = document.createElement("li"), a = document.createElement("a");
            a.href = n.edit_url; a.textContent = `${n.code} — ${n.title}`;
            li.append(a, document.createTextNode(` (${n.kind}${n.covered === false ? ", uncovered" : n.status ? `, ${n.status}` : ""})`)); records.append(li);
        }
        for (const e of edges) {
            const li = document.createElement("li");
            li.textContent = `${e.a.code} (${e.a.kind}) ${e.kind === "dependency" ? "→" : "—"} ${e.b.code} (${e.b.kind})`; links.append(li);
        }
        $("records").append(records); $("links").append(links); $("list").hidden = false;
    }
    async function load() {
        try {
            const response = await fetch(root.dataset.endpoint, { cache: "no-store", headers: { Accept: "application/json" } });
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            const data = await response.json();
            nodes = data.nodes; byKey = new Map(nodes.map(n => [n.key, n]));
            edges = data.edges.map(e => ({ ...e, a: byKey.get(e.source), b: byKey.get(e.target) }));
            if (byKey.size !== nodes.length || edges.some(e => !e.a || !e.b)) throw new Error("Invalid workspace graph");
            $("summary").textContent = `${nodes.length} records · ${edges.length} relationships`;
            if (!nodes.length) { message("No records yet. Create a requirement or test case to begin."); return; }
            renderList();
            if (nodes.length > LIMIT || edges.length > EDGE_LIMIT) {
                message(`Interactive rendering is limited to ${LIMIT} nodes and ${EDGE_LIMIT} relationships. All records and relationships are available in the text view below.`);
                $("list").open = true; return;
            }
            canvas.hidden = false; renderGraph();
            for (const button of root.querySelectorAll(".atlas-controls button")) button.disabled = false;
        } catch (error) {
            canvas.hidden = true; $("summary").textContent = "Workspace unavailable";
            message("Could not load the relationship atlas. Reload the page or use Relationships.");
            console.error(error);
        }
    }
    load();
})();
