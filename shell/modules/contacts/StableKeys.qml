import QtQuick

// A list of keys that stays the same object while the keys stay the same:
// every state push makes new arrays, and a Repeater given one remakes
// every row (a flicker). Rows then read their data by key.
//   source: the keys (any new array); keys: what the Repeater takes
QtObject {
    id: root

    property var source: []
    property var keys: []
    property string joined: ""

    function sync(): void {
        const j = (source ?? []).join("\n");
        if (j === joined)
            return;
        joined = j;
        keys = (source ?? []).slice();
    }
    onSourceChanged: sync()
    Component.onCompleted: sync()
}
