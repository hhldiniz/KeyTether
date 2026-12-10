.pragma library

// On-screen keyboard layouts. A USB keyboard sends key positions and the
// computer turns them into characters with its own layout, so the labels
// follow the layout chosen for the computer. Keys are identified by their
// KeyboardEvent.code name, which the Rust backend maps to HID usages.
// "width" is in key units; every row adds up to 15 units.

// Layouts the computer may use. The ids match the backend's.
var layouts = [
    { id: "us", name: "English (US)", shortName: "US" },
    { id: "br", name: "Português (Brasil, ABNT2)", shortName: "ABNT2" }
]

function find(id) {
    for (var i = 0; i < layouts.length; i++) {
        if (layouts[i].id === id)
            return layouts[i]
    }
    return layouts[0]
}

// Layout to start with: the phone's language is the best guess for the
// computer's layout.
function defaultLayout(localeName) {
    return localeName.indexOf("pt_BR") === 0 ? "br" : "us"
}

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

// Digit keys with their shifted symbols, in key order from 1 to 0.
function digits(shifted) {
    return "1234567890".split("").map(function (d, i) {
        return key("Digit" + d, d, shifted[i])
    })
}

var us = [
    [key("Backquote", "`", "~")]
        .concat(digits(["!", "@", "#", "$", "%", "^", "&", "*", "(", ")"]))
        .concat([key("Minus", "-", "_"), key("Equal", "=", "+"),
                 special("Backspace", "⌫", 2)]),

    [special("Tab", "Tab", 1.5)]
        .concat(letters("qwertyuiop"))
        .concat([key("BracketLeft", "[", "{"), key("BracketRight", "]", "}"),
                 key("Backslash", "\\", "|", 1.5)]),

    [special("CapsLock", "Caps", 1.75)]
        .concat(letters("asdfghjkl"))
        .concat([key("Semicolon", ";", ":"), key("Quote", "'", "\""),
                 special("Enter", "Enter", 2.25)]),

    [special("ShiftLeft", "Shift", 2.25)]
        .concat(letters("zxcvbnm"))
        .concat([key("Comma", ",", "<"), key("Period", ".", ">"), key("Slash", "/", "?"),
                 special("ShiftRight", "Shift", 2.75)])
]

// ABNT2 has two more keys than US: "\ |" next to the left Shift and "/ ?"
// next to the right one. Its Enter spans two rows, so it is shown on both.
// ´ ` ~ ^ ¨ are dead keys: they accent the next letter.
var br = [
    [key("Backquote", "'", "\"")]
        .concat(digits(["!", "@", "#", "$", "%", "¨", "&", "*", "(", ")"]))
        .concat([key("Minus", "-", "_"), key("Equal", "=", "+"),
                 special("Backspace", "⌫", 2)]),

    [special("Tab", "Tab", 1.5)]
        .concat(letters("qwertyuiop"))
        .concat([key("BracketLeft", "´", "`"), key("BracketRight", "[", "{"),
                 special("Enter", "Enter", 1.5)]),

    [special("CapsLock", "Caps", 1.75)]
        .concat(letters("asdfghjkl"))
        .concat([key("Semicolon", "ç", "Ç"), key("Quote", "~", "^"),
                 key("Backslash", "]", "}"), special("Enter", "Enter", 1.25)]),

    [special("ShiftLeft", "Shift", 1.25), key("IntlBackslash", "\\", "|")]
        .concat(letters("zxcvbnm"))
        .concat([key("Comma", ",", "<"), key("Period", ".", ">"), key("Slash", ";", ":"),
                 key("IntlRo", "/", "?"), special("ShiftRight", "Shift", 1.75)])
]

var functionRow = [special("Escape", "Esc")]
    .concat([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12].map(function (n) {
        return special("F" + n, "F" + n)
    }))
    .concat([special("Delete", "Del", 2)])

var arrows = [
    special("ArrowLeft", "←"), special("ArrowUp", "↑"),
    special("ArrowDown", "↓"), special("ArrowRight", "→")
]

var navigation = [
    special("Home", "Home"), special("PageUp", "PgUp"),
    special("PageDown", "PgDn"), special("End", "End")
]

// The space bar shows the layout's short name, as on phone keyboards.
function spaceRow(fnLayer, layoutId) {
    var name = find(layoutId).shortName
    return [
        special("ControlLeft", "Ctrl", 1.25),
        special("MetaLeft", "Super", 1.25),
        special("AltLeft", "Alt", 1.25),
        key("Space", name, name, 5),
        special("AltRight", "AltGr", 1.25),
        // Switches the layer; not sent to the computer.
        { code: "", label: "Fn", shiftLabel: "Fn", width: 1, special: true, fn: true }
    ].concat(fnLayer ? navigation : arrows)
}

// Rows of the layout `layoutId`. The Fn layer swaps the digit row for Esc,
// F1-F12 and Delete, and the arrows for Home, Page Up, Page Down and End.
function rows(fnLayer, layoutId) {
    var main = layoutId === "br" ? br : us
    return [
        fnLayer ? functionRow : main[0],
        main[1],
        main[2],
        main[3],
        spaceRow(fnLayer, layoutId)
    ]
}

// Empty space between groups of keys.
function gap(width) {
    return { code: "", label: "", shiftLabel: "", width: width, special: true, gap: true }
}

function functionKeys(first, last) {
    var keys = []
    for (var n = first; n <= last; n++)
        keys.push(special("F" + n, "F" + n, 13 / 12))
    return keys
}

// Alternative keyboard with only the function, editing and navigation keys,
// larger than on the full keyboard. Its keys do not depend on the layout.
// Every row adds up to `functionKeyboardWidth` units: six function keys, or
// two groups of three keys with half a key between them, as on a computer
// keyboard, with the arrows as an inverted T under Delete, End and Page Down.
var functionKeyboardWidth = 6.5

var functionKeyboard = [
    functionKeys(1, 6),
    functionKeys(7, 12),
    [special("Escape", "Esc"), special("Tab", "Tab"), special("Backspace", "⌫"), gap(0.5),
     special("Insert", "Ins"), special("Home", "Home"), special("PageUp", "PgUp")],
    [special("Space", "Space", 2), special("Enter", "Enter"), gap(0.5),
     special("Delete", "Del"), special("End", "End"), special("PageDown", "PgDn")],
    [special("ShiftLeft", "Shift", 3), gap(1.5),
     special("ArrowUp", "↑"), gap(1)],
    [special("ControlLeft", "Ctrl"), special("MetaLeft", "Super"), special("AltLeft", "Alt"), gap(0.5),
     special("ArrowLeft", "←"), special("ArrowDown", "↓"), special("ArrowRight", "→")]
]
