.pragma library

// On-screen keyboard layout (US). Keys are identified by their
// KeyboardEvent.code name, which the Rust backend maps to HID usages.
// "width" is in key units; every row adds up to 15 units.

function key(code, label, shiftLabel, width) {
    return { code: code, label: label, shiftLabel: shiftLabel || label, width: width || 1 }
}

function special(code, label, width) {
    return { code: code, label: label, shiftLabel: label, width: width || 1, special: true }
}

function letters(chars) {
    return chars.split("").map(function (c) {
        return key("Key" + c.toUpperCase(), c, c.toUpperCase())
    })
}

var digitRow = [
    key("Backquote", "`", "~"),
    key("Digit1", "1", "!"), key("Digit2", "2", "@"), key("Digit3", "3", "#"),
    key("Digit4", "4", "$"), key("Digit5", "5", "%"), key("Digit6", "6", "^"),
    key("Digit7", "7", "&"), key("Digit8", "8", "*"), key("Digit9", "9", "("),
    key("Digit0", "0", ")"), key("Minus", "-", "_"), key("Equal", "=", "+"),
    special("Backspace", "⌫", 2)
]

var functionRow = [special("Escape", "Esc")]
    .concat([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12].map(function (n) {
        return special("F" + n, "F" + n)
    }))
    .concat([special("Delete", "Del", 2)])

var topRow = [special("Tab", "Tab", 1.5)]
    .concat(letters("qwertyuiop"))
    .concat([key("BracketLeft", "[", "{"), key("BracketRight", "]", "}"),
             key("Backslash", "\\", "|", 1.5)])

var homeRow = [special("CapsLock", "Caps", 1.75)]
    .concat(letters("asdfghjkl"))
    .concat([key("Semicolon", ";", ":"), key("Quote", "'", "\""),
             special("Enter", "Enter", 2.25)])

var bottomRow = [special("ShiftLeft", "Shift", 2.25)]
    .concat(letters("zxcvbnm"))
    .concat([key("Comma", ",", "<"), key("Period", ".", ">"), key("Slash", "/", "?"),
             special("ShiftRight", "Shift", 2.75)])

var arrows = [
    special("ArrowLeft", "←"), special("ArrowUp", "↑"),
    special("ArrowDown", "↓"), special("ArrowRight", "→")
]

var navigation = [
    special("Home", "Home"), special("PageUp", "PgUp"),
    special("PageDown", "PgDn"), special("End", "End")
]

function spaceRow(fnLayer) {
    return [
        special("ControlLeft", "Ctrl", 1.25),
        special("MetaLeft", "Super", 1.25),
        special("AltLeft", "Alt", 1.25),
        key("Space", "", "", 5),
        special("AltRight", "AltGr", 1.25),
        // Switches the layout; not sent to the computer.
        { code: "", label: "Fn", shiftLabel: "Fn", width: 1, special: true, fn: true }
    ].concat(fnLayer ? navigation : arrows)
}

// Rows of the layout. The Fn layer swaps the digit row for Esc, F1-F12 and
// Delete, and the arrows for Home, Page Up, Page Down and End.
function rows(fnLayer) {
    return [
        fnLayer ? functionRow : digitRow,
        topRow,
        homeRow,
        bottomRow,
        spaceRow(fnLayer)
    ]
}
