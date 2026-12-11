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
