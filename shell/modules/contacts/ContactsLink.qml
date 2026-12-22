pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// The connection to the contacts service (its socket, servicekit's
// versioned hello): `state` into `info`, `changed` as a signal, every
// answer to a request as `reply`. Starts the service when none answers.
Singleton {
    id: root

    readonly property bool connected: link.connected && link.versionOk
    property var info: null
    property bool autoStart: false
    property bool stopped: false
    readonly property bool starting: link.starting
    property int misses: 0

    signal hello
    signal changed
    signal reply(var msg)

    function ensure(): void {
        if (connected || starting)
            return;
        stopped = false;
        console.info("contacts: no service answers; starting one");
        link.start();
    }
    onConnectedChanged: {
        if (connected)
            misses = 0;
    }

    function send(obj: var): void {
        if (connected)
            link.send(obj);
    }

    ServiceLink {
        id: link
        app: "contacts"
        binEnv: "SPECTRA_CONTACTS"
        onHello: ok => {
            root.stopped = false;
            if (ok)
                root.hello();
        }
        onLost: root.info = null
        onRetried: {
            root.misses += 1;
            if (root.autoStart && !root.stopped && root.misses >= 2)
                root.ensure();
        }
        onMessage: msg => {
            if (msg.type === "bye")
                root.stopped = true;
            else if (msg.type === "state")
                root.info = msg.contacts ?? null;
            else if (msg.type === "changed")
                root.changed();
            else if (msg.type === "error")
                console.warn("contacts: " + (msg.message ?? "error"));
            else if (msg.req !== undefined)
                root.reply(msg);
        }
    }
}
