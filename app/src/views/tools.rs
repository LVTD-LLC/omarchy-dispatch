//! Free tools. The page works as a plain list without JavaScript; `assets/shortcuts.js` adds the checker.

use crate::shortcuts::{KEYS, Shortcuts, TITLE};
use maud::{Markup, html};

pub fn shortcuts(data: &Shortcuts) -> Markup {
    let mut groups: Vec<&str> = Vec::new();
    for row in &data.rows {
        if groups.last() != Some(&row.group.as_str()) {
            groups.push(&row.group);
        }
    }
    html! {
        article class="page tool" {
            header class="blog-heading" {
                h1 { (TITLE) }
                p class="lede" {
                    "Pick a combination to see whether Omarchy already uses it. You get the line to paste, "
                    "or go straight to " a href="#list" { "the full list" } "."
                }
            }
            form class="tool-panel" data-shortcut-checker {
                fieldset {
                    legend { "Your combination" }
                    div class="tool-keys" {
                        @for (name, label, on) in [("super", "Super", true), ("shift", "Shift", true), ("ctrl", "Ctrl", false), ("alt", "Alt", false)] {
                            label class="tool-mod" { input type="checkbox" name=(name) checked[on] autocomplete="off"; (label) }
                        }
                        label class="tool-key" {
                            span class="visually-hidden" { "Key" }
                            select name="key" autocomplete="off" {
                                @for (group, keys) in KEYS {
                                    optgroup label=(group) {
                                        @for (value, label, spelled) in *keys {
                                            option value=(value) data-spelled=(spelled) selected[*value == "s"] { (label) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div role="status" {
                    p class="tool-verdict" data-verdict { strong { "Taken." } " Super + Shift + S does this now: Google Maps." }
                    p class="muted" data-note { "If you used Remove > Preinstalls in the Omarchy menu, this one is already free. The line below works either way." }
                }
                p class="visually-hidden" role="status" data-said {}
                fieldset class="tool-action" {
                    legend { "What it should do" }
                    label { "Action"
                        select name="action" autocomplete="off" {
                            option value="command" { "Run a command" }
                            option value="webapp" { "Open a website" }
                            option value="launch" { "Open an app" }
                            option value="tui" { "Open a terminal program" }
                            option value="off" { "Nothing, turn it off" }
                        }
                    }
                    label data-field { "Name in the shortcut list" input name="name" value="Screenshot" autocomplete="off" spellcheck="false"; }
                    label data-field { span data-value-label { "Command" } input name="value" value="omarchy-capture-screenshot" autocomplete="off" autocapitalize="off" spellcheck="false"; }
                }
                div class="tool-output" {
                    pre tabindex="0" aria-label="Line for bindings.lua" { code data-line { "o.rebind(\"SUPER + SHIFT + S\", \"Screenshot\", \"omarchy-capture-screenshot\")" } }
                    button class="btn btn-primary" type="button" data-copy { "Copy line" }
                }
                p class="small" {
                    "Paste it at the end of " code { "~/.config/hypr/bindings.lua" }
                    ". Saving the file applies it."
                }
                noscript { p class="alert" { "The checker needs JavaScript. The list below works without it." } }
            }

            section class="tool-list" aria-labelledby="list" {
                div class="tool-list-head" {
                    h2 id="list" { "All default shortcuts in Omarchy " (data.version) }
                    button class="btn" type="button" data-print { "Print the list" }
                }
                label class="tool-filter" { span { "Search the list" } input type="search" data-filter placeholder="Try screenshot or Super + K" autocomplete="off"; }
                p class="muted tool-count" role="status" data-count {}
                @for group in groups {
                    section class="tool-group" data-group {
                        h3 { (group) }
                        table {
                            thead class="visually-hidden" { tr { th scope="col" { "Shortcut" } th scope="col" { "What it does" } } }
                            tbody {
                                @for row in data.rows.iter().filter(|row| row.group == group) {
                                    tr data-app[row.app]
                                        data-binds=(serde_json::to_string(&row.binds.iter().map(|bind| [&bind.chord, &bind.spelled, &bind.does]).collect::<Vec<_>>()).unwrap_or_default()) {
                                        th scope="row" { (row.label) }
                                        td { (row.does) @if row.app { span class="tool-app" title="Goes away with Remove > Preinstalls" { "*" } } }
                                    }
                                }
                            }
                        }
                    }
                }
                p class="muted small" { "* Belongs to a preinstalled app. These go away if you use Remove > Preinstalls in the Omarchy menu." }
            }

            div class="prose tool-notes" {
                h2 { "Why the exact line matters" }
                p {
                    "Omarchy has two commands for this. " code { "o.bind" } " adds a shortcut and leaves the old one alone, so on a key that "
                    "is taken you get both actions. " code { "o.rebind" } " removes the old one first, but only if you write the keys the way Omarchy did."
                }
                p {
                    "That is easy to get wrong. Omarchy writes the 1 key as " code { "code:10" } ", and its shortcut for opening the "
                    "file manager in the current folder is " code { "SUPER + ALT + SHIFT + F" } ", not " code { "SUPER + SHIFT + ALT + F" }
                    ". The checker copies Omarchy's own spelling for you."
                }
                h2 { "Pick a key that will stay free" }
                p {
                    "Omarchy gives each group of keys one job. " code { "Super" } " is for windows and workspaces, " code { "Super + Shift" }
                    " is for apps, and " code { "Super + Ctrl" } " is for panels and menus. The "
                    a href="https://omarchy.org/manual/hotkeys/" { "Omarchy manual" }
                    " asks people to follow the same plan, so put your own app on a free " code { "Super + Shift" }
                    " key. Add " code { "Alt" } " only for a variation on the same shortcut, like a private browser window."
                }
                p {
                    "Keep " code { "Super" } " in the combination if you can. Without it, you may take a key away from the app you're using. "
                    code { "Ctrl + S" } " is free in Omarchy, for example, but it saves your file in most apps."
                }
                h2 { "If your computer shows something else" }
                p {
                    "This page knows Omarchy's defaults, not your changes. Press " code { "Super + K" } " to see the shortcuts on your own computer. "
                    "The list is for a US keyboard and the standard edition. On many other keyboards the slash shortcuts, and on some the "
                    "period one, are written in a different way, and the China edition has different app shortcuts."
                }
                p {
                    "Three kinds of shortcut are missing from the list. Dictation adds " code { "Alt + Space" } " and " code { "Right Alt" }
                    " after you set it up. Japanese keyboards get one extra, for zooming in. And shortcuts inside an app aren't included, such as "
                    code { "Alt + Shift + L" } ", which copies the page address in Omarchy's browser."
                }
                p {
                    "For more examples, or if your shortcuts stopped working after an update, see "
                    a href="/blog/omarchy-change-keybindings" { "how to change keybindings in Omarchy" }
                    ". Shortcuts for apps you never use go away when you "
                    a href="/blog/omarchy-remove-preinstalled-apps" { "remove the preinstalled apps" }
                    ". Scrolling and right-click are in the " a href="/blog/omarchy-touchpad" { "touchpad guide" } "."
                }
                h2 { "Do it inside Omarchy instead" }
                p {
                    "If you'd rather press keys on a picture of a keyboard, dai199's "
                    a href="https://github.com/dai199/omarchy-visual-keybindings" { "Visual Keybindings" }
                    " plugin shows the shortcuts you have now and can save new ones. For a two-page PDF made from the manual, see "
                    a href="https://github.com/jozefant/omarchy-hotkeys" { "jozefant's cheat sheet" }
                    ". We haven't tested either one."
                }
                h2 { "How we made the list" }
                p {
                    "We loaded the shortcut files from Omarchy " (data.version) " with a stand-in for Hyprland, the program that handles the keys, "
                    "and recorded every shortcut they set. We then ran the checker's lines for every listed combination through the same files and confirmed "
                    "that the old action was gone and only the new one was left. We did not press the keys on a real computer."
                }
                p { "Something wrong? " a href="/contact" { "Tell us" } "." }
            }
            aside class="blog-signup" aria-label="Weekly email" {
                p { "Omarchy Dispatch is an independent weekly about what people are building and customizing with Omarchy." }
                (super::newsletter::signup())
            }
        }
    }
}
