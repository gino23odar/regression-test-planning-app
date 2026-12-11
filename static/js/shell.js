(() => {
    "use strict";

    const shell = document.getElementById("app-shell");
    const toggle = document.getElementById("sidebar-toggle");
    const currentPage = document.getElementById("current-page");
    if (!shell || !toggle || !currentPage) return;

    const links = Array.from(document.querySelectorAll("#workspace-nav a[data-nav]"));
    const path = window.location.pathname.replace(/\/+$/, "") || "/";
    const active = links.find((link) => {
        const target = link.getAttribute("href");
        return target === "/" ? path === "/" : path === target || path.startsWith(`${target}/`);
    });
    if (active) {
        active.setAttribute("aria-current", "page");
        currentPage.textContent = active.querySelector(".nav-label").textContent.trim();
    }

    const preferenceKey = "testpilot.navigation.compact";
    let compact = false;
    try {
        compact = window.localStorage.getItem(preferenceKey) === "true";
    } catch (_) {
        // Navigation is still functional when browser storage is unavailable
    }

    function setCompact(value) {
        compact = value;
        shell.classList.toggle("is-compact", compact);
        toggle.setAttribute("aria-pressed", String(compact));
    }

    setCompact(compact);
    toggle.addEventListener("click", () => {
        setCompact(!compact);
        try {
            window.localStorage.setItem(preferenceKey, String(compact));
        } catch (_) {
            // The preference is optional; keep the current view usable
        }
    });
    toggle.hidden = false;
})();

// Local filtering of the server-rendered management lists; no record mutation
(() => {
    "use strict";
    for (const controls of document.querySelectorAll("[data-record-filter]")) {
        const table = document.getElementById(controls.dataset.recordFilter);
        const search = controls.querySelector("input[type=search]");
        const status = controls.querySelector("select");
        const count = controls.querySelector("output");
        const clear = controls.querySelector("button");
        const empty = document.getElementById(`${controls.dataset.recordFilter}-empty`);
        if (!table || !search || !status || !count || !clear || !empty) continue;
        const rows = Array.from(table.querySelectorAll("tbody tr"));
        const records = rows.map(row => ({ row, text: Array.from(row.cells).slice(0, -1).map(cell => cell.textContent).join(" ").toLocaleLowerCase() }));
        function apply() {
            const terms = search.value.trim().toLocaleLowerCase().split(/\s+/).filter(Boolean);
            let visible = 0;
            for (const {row, text} of records) {
                const matches = terms.every(term => text.includes(term)) && (status.value === "all" || row.dataset.recordStatus === status.value);
                row.hidden = !matches;
                if (matches) visible++;
            }
            count.textContent = `${visible} of ${rows.length} records`;
            empty.hidden = visible !== 0;
        }
        search.addEventListener("input", apply);
        status.addEventListener("change", apply);
        clear.addEventListener("click", () => { search.value = ""; status.value = "all"; apply(); search.focus(); });
        apply();
        controls.hidden = false;
    }
})();
