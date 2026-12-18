const root = document.getElementById(__ROOT__);
const label = document.getElementById(__LABEL__);
if (root) {
    const owner = {};
    root.g3RefreshSession = owner;
    // Visual state belongs to this gesture, not the app's background fetches.
    root.setAttribute("data-state", "idle");
    const THRESHOLD = __THRESHOLD__;
    const ELASTIC = __ELASTIC__;
    const TEXT = { pull: __PULL__, release: __RELEASE__, refreshing: __REFRESHING__ };
    let dragging = false;
    let pending = false;
    let settleTimer = 0;
    let engaged = false;
    let startX = 0;
    let startY = 0;
    let pull = 0;
    const scrollParent = () => {
        let el = root.parentElement;
        while (el) {
            const overflow = getComputedStyle(el).overflowY;
            if ((overflow === "auto" || overflow === "scroll") && el.scrollHeight > el.clientHeight) {
                return el;
            }
            el = el.parentElement;
        }
        return null;
    };
    const available = () => !pending && root.dataset.refreshing !== "true" && root.dataset.disabled !== "true";
    const atTop = () => {
        const parent = scrollParent();
        return !parent || parent.scrollTop <= 0;
    };
    const setPull = (distance) => {
        pull = distance;
        root.style.setProperty("--g3-refresher-pull", distance + "px");
        root.style.setProperty("--g3-refresher-progress", Math.min(distance / THRESHOLD, 1.4));
        root.setAttribute("data-state", distance > 0 ? "pulling" : "idle");
        if (label) label.textContent = distance >= THRESHOLD ? TEXT.release : TEXT.pull;
    };
    // The script edits the label outside Dioxus, so it restores it itself once
    // the app's `refreshing` flag clears; a fast refresh may never re-render it.
    // While refreshing, the content sits an indicator's height lower. A reader
    // who scrolled on before the refresh finished had it slide back up under
    // them, along with whatever they were reading, at the moment the new rows
    // landed. With scroll enough to spare, the shift is traded for scroll in
    // one frame instead, so nothing on screen moves. Nearer the top, where the
    // indicator is still in view, it closes as it always did.
    const rest = () => {
        const content = root.querySelector(":scope > .g3-refresher-content");
        const parent = scrollParent();
        let shift = 0;
        try {
            if (content) shift = new DOMMatrixReadOnly(getComputedStyle(content).transform).m42;
        } catch (_) {}
        if (!content || !parent || shift <= 0 || parent.scrollTop < shift) {
            root.setAttribute("data-state", "idle");
            return;
        }
        content.style.transition = "none";
        root.setAttribute("data-state", "idle");
        parent.scrollTop -= shift;
        void content.offsetHeight;
        content.style.transition = "";
    };
    const settle = () => {
        if (root.dataset.refreshing === "true") {
            if (label) label.textContent = TEXT.refreshing;
            settleTimer = setTimeout(settle, 100);
            return;
        }
        pending = false;
        rest();
        root.style.setProperty("--g3-refresher-progress", "0");
        if (label) label.textContent = TEXT.pull;
    };
    const down = (x, y) => {
        if (dragging || !available() || !atTop()) return;
        dragging = true;
        engaged = false;
        startX = x;
        startY = y;
    };
    const move = (x, y, event) => {
        if (!dragging) return;
        const dy = y - startY;
        // A sideways drag belongs to whatever scrolls sideways under the
        // finger, such as a chip strip.
        if (!engaged && Math.abs(x - startX) > Math.abs(dy)) {
            dragging = false;
            return;
        }
        if (dy <= 0) {
            if (engaged) {
                engaged = false;
                setPull(0);
            }
            return;
        }
        if (!engaged) {
            if (!atTop()) return;
            engaged = true;
        }
        if (event && event.cancelable) event.preventDefault();
        setPull(Math.min(dy > THRESHOLD ? THRESHOLD + (dy - THRESHOLD) * ELASTIC : dy, THRESHOLD * 2.5));
    };
    const up = () => {
        if (!dragging) return;
        dragging = false;
        if (!engaged) return;
        engaged = false;
        if (pull >= THRESHOLD) {
            root.style.setProperty("--g3-refresher-pull", "0px");
            root.style.setProperty("--g3-refresher-progress", "1");
            root.setAttribute("data-state", "refreshing");
            if (label) label.textContent = TEXT.refreshing;
            pending = true;
            dioxus.send(true);
            settleTimer = setTimeout(settle, 100);
        } else {
            setPull(0);
        }
    };
    const cancel = () => { dragging = false; engaged = false; setPull(0); };
    // Who owns a touch is settled when the finger lands, from `touch-action`;
    // without it the browser learns of the pull only from the first
    // `touchmove`'s preventDefault. On a phone whose page is busy just then
    // (an Android web view with a toast up, say) that answer came too late:
    // the browser had begun its own overscroll, made the rest of the moves
    // uncancelable and cancelled the pointer, so the list jumped between the
    // pull and the stretch and never pulled fully. At the top a downward drag
    // can only be the pull, so the refresher says so in advance. Scrolling
    // down (the finger moving up) and sideways stay the browser's.
    const claim = (top) => {
        const value = top ? "pan-x pan-down" : "";
        if (root.style.touchAction !== value) root.style.touchAction = value;
    };
    claim(atTop());
    // A pull starts on the refresher but may end anywhere: moves and releases
    // are heard on the window, so dragging past the refresher (or out of the
    // window) still lets go instead of leaving the indicator stuck.
    const listeners = new AbortController();
    const alive = () => {
        if (root.isConnected) return true;
        listeners.abort();
        return false;
    };
    const opts = { signal: listeners.signal };
    root.addEventListener("pointerdown", (e) => { if (e.pointerType === "mouse" && e.button === 0) down(e.clientX, e.clientY); }, opts);
    window.addEventListener("pointermove", (e) => { if (e.pointerType === "mouse" && alive()) move(e.clientX, e.clientY, null); }, opts);
    window.addEventListener("pointerup", (e) => { if (e.pointerType === "mouse" && alive()) up(); }, opts);
    window.addEventListener("pointercancel", () => { if (alive()) cancel(); }, opts);
    window.addEventListener("blur", () => { if (alive()) cancel(); }, opts);
    document.addEventListener("mouseleave", () => { if (alive()) cancel(); }, opts);
    root.addEventListener("touchstart", (e) => { if (e.touches.length === 1) down(e.touches[0].clientX, e.touches[0].clientY); else cancel(); }, { passive: true, signal: listeners.signal });
    root.addEventListener("touchmove", (e) => move(e.touches[0].clientX, e.touches[0].clientY, e), { passive: false, signal: listeners.signal });
    root.addEventListener("touchend", (e) => e.touches.length ? cancel() : up(), opts);
    root.addEventListener("touchcancel", cancel, opts);
    document.addEventListener("scroll", (e) => {
        const target = e.target;
        if (target instanceof Element && target !== root && target.contains(root) && alive()) claim(target.scrollTop <= 0);
    }, { capture: true, passive: true, signal: listeners.signal });
    try { await dioxus.recv(); } finally {
        listeners.abort(); clearTimeout(settleTimer);
        if (root.g3RefreshSession === owner) { cancel(); claim(false); if (label) label.textContent = TEXT.pull; delete root.g3RefreshSession; }
    }
}
