// Runs in KWin, so the windows come back even if Trilith crashes.
const PROGRAM = 0; // Replaced by the number of our process.
const before = workspace.activeWindow;
const away = workspace.stackingOrder.filter(window =>
    window.normalWindow && window.minimizable && !window.minimized
    && (window.desktops.length === 0 || window.desktops.includes(workspace.currentDesktop)));
let ours = []; // One for every screen.
let opened = false;
let back = false;

function restore() {
    if (back) {
        return;
    }
    back = true;
    // From back to front, so they are stacked as they were.
    for (const window of away) {
        if (workspace.stackingOrder.includes(window)) {
            window.minimized = false;
        }
    }
    if (before && away.includes(before) && workspace.stackingOrder.includes(before)) {
        workspace.activeWindow = before;
    }
}

workspace.windowAdded.connect(window => {
    // Widgets get their windows back before these close, and aren't docks.
    if (window.pid === PROGRAM && window.dock) {
        ours.push(window);
        opened = true;
    }
});
workspace.windowRemoved.connect(window => {
    if (!ours.includes(window)) {
        return;
    }
    ours = ours.filter(other => other !== window);
    if (ours.length === 0) {
        restore();
    }
});
// In case ours never opens.
const patience = new QTimer();
patience.interval = 4000;
patience.singleShot = true;
patience.timeout.connect(() => {
    if (!opened) {
        restore();
    }
});
patience.start();

for (const window of away) {
    window.minimized = true;
}
