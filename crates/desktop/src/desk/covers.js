const LISTENER = "";
const TELLING = ["frameGeometryChanged", "minimizedChanged", "fullScreenChanged", "opacityChanged",
    "desktopsChanged", "activitiesChanged", "hiddenChanged"];
let last = null;

function shows(window) {
    const desktop = workspace.currentDesktopForScreen
        ? workspace.currentDesktopForScreen(window.output) : workspace.currentDesktop;
    return (window.normalWindow || window.fullScreen) && !window.deleted
        && !window.minimized && !window.hidden && window.opacity === 1
        && (window.desktops.length === 0 || window.desktops.includes(desktop))
        && (window.activities.length === 0 || window.activities.includes(workspace.currentActivity));
}

// Waits a moment, since windows that are dragged tell of every step.
const pause = new QTimer();
pause.interval = 250;
pause.singleShot = true;
pause.timeout.connect(() => {
    const lines = workspace.stackingOrder.filter(shows).map(window => {
        const area = window.frameGeometry;
        return [area.x, area.y, area.width, area.height, window.desktopFileName].join(" ");
    });
    const now = lines.join("\n");
    if (now !== last) {
        last = now;
        callDBus(LISTENER, "/", "dev.megalith.Trilith.Windows", "Covers", now);
    }
});

function look() {
    if (!pause.active) {
        pause.start();
    }
}

function follow(window) {
    for (const name of TELLING) {
        if (window[name]) {
            window[name].connect(look);
        }
    }
    look();
}

workspace.windowAdded.connect(follow);
workspace.windowRemoved.connect(look);
workspace.windowActivated.connect(look);
workspace.currentDesktopChanged.connect(look);
workspace.currentActivityChanged.connect(look);
workspace.stackingOrder.forEach(follow);
look();
