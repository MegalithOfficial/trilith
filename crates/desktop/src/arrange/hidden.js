// Runs in KWin. Puts away the windows that are open now and brings them back
// when the window we arrange the desktop in closes, whatever the reason.
// Windows that open in between, such as a screenshot tool, are left alone.
const PROGRAM = 0; // Replaced by the number of our process.
const before = workspace.activeWindow;
const away = workspace.stackingOrder.filter(window =>
    window.normalWindow && window.minimizable && !window.minimized && window.pid !== PROGRAM
    && (window.desktops.length === 0 || window.desktops.includes(workspace.currentDesktop)));
let ours = null;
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
    if (!ours && window.pid === PROGRAM) {
        ours = window;
    }
});
workspace.windowRemoved.connect(window => {
    if (window === ours) {
        restore();
    }
});
// In case ours never opens.
const patience = new QTimer();
patience.interval = 4000;
patience.singleShot = true;
patience.timeout.connect(() => {
    if (!ours) {
        restore();
    }
});
patience.start();

for (const window of away) {
    window.minimized = true;
}
