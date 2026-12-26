//! The keyboard of an open `Dropdown`: navigation along a menu level, into
//! and out of submenus, activation, and type-to-select.

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Event, KeyboardEvent};
use wingy_hypertext::class::DROPDOWN_SUBMENU;

use super::{
    click_as, close_and_restore_focus, close_submenu, close_submenus_outside, current_item, current_menu,
    deepest_open_submenu, enabled_items, item_label, open_dropdowns, open_submenu, set_active_item, set_dropdown_open,
    submenu_of,
};
use crate::util::direction::is_rtl;
use crate::util::typeahead::{TypeaheadKey, typeahead_buffer, update_typeahead_buffer};

/// Handles a key for the top-most open dropdown. A key the menu takes is
/// canceled and goes no further; the others pass on untouched.
///
/// - [Escape] collapses the deepest open submenu, or closes the menu and returns the focus; [Tab] closes the menu and
///   lets the focus move on.
/// - The vertical arrows, [Home] and [End] move along the current menu level.
/// - The arrow towards the end of the line enters the submenu of the current item, the opposite one leaves the submenu.
/// - [Enter] and [Space] activate the current item.
/// - Any other printable key selects by typing.
pub(super) fn handle_keydown(event: &Event) -> Option<()> {
    let keyboard: &KeyboardEvent = event.dyn_ref()?;

    // The top-most open dropdown owns the keyboard.
    let dropdown = open_dropdowns().last()?;
    let key = keyboard.key();

    // Escape collapses the deepest submenu, or closes the dropdown
    if key == "Escape" {
        event.prevent_default();
        event.stop_propagation();

        if let Some(item) = deepest_open_submenu(&dropdown) {
            set_active_item(&dropdown, Some(&item));
            spawn_local(async move {
                close_submenu(item).await;
            });
        } else {
            close_and_restore_focus(&dropdown, &dropdown);
        }
        return Some(());
    }

    if key == "Tab" {
        set_dropdown_open(&dropdown, false, &dropdown);
        return Some(());
    }

    let menu = current_menu(&dropdown)?;
    let items: Vec<_> = enabled_items(&menu).collect();
    let active = current_item(&dropdown);

    // Submenus open towards the end side, so the arrows swap in right-to-left
    let (enter_key, leave_key) = if is_rtl(&dropdown) {
        ("ArrowLeft", "ArrowRight")
    } else {
        ("ArrowRight", "ArrowLeft")
    };

    // Navigate the current menu level
    if matches!(key.as_str(), "ArrowUp" | "ArrowDown" | "Home" | "End") {
        event.prevent_default();
        event.stop_propagation();

        if items.is_empty() {
            return Some(());
        }

        let current_index = active
            .as_ref()
            .and_then(|active| items.iter().position(|item| item.is_same_node(Some(active))));
        let last = items.len() - 1;
        let new_index = match key.as_str() {
            "ArrowDown" => current_index.map_or(0, |index| if index >= last { 0 } else { index + 1 }),
            "ArrowUp" => current_index.map_or(last, |index| if index == 0 { last } else { index - 1 }),
            "Home" => 0,
            _ => last,
        };
        let item = items.get(new_index);
        set_active_item(&dropdown, item);
        if let Some(item) = item {
            close_submenus_outside(&dropdown, item);
        }
        return Some(());
    }

    // Enter the submenu of the active item
    if key == enter_key {
        if let Some(active) = active.filter(|active| submenu_of(active).is_some()) {
            event.prevent_default();
            event.stop_propagation();
            spawn_local(async move {
                open_submenu(active, true).await;
            });
        }
        return Some(());
    }

    // Leave the current submenu, returning to the item that owns it
    if key == leave_key {
        if menu.class_list().contains(DROPDOWN_SUBMENU)
            && let Some(item) = menu.parent_element()
        {
            event.prevent_default();
            event.stop_propagation();
            set_active_item(&dropdown, Some(&item));
            spawn_local(async move {
                close_submenu(item).await;
            });
        }
        return Some(());
    }

    // Activate the current item; space also feeds the type-to-select buffer.
    // Without an item the key is not the menu's: it goes on to whatever holds
    // the focus — the trigger, say.
    if key == "Enter" || (key == " " && typeahead_buffer(&dropdown).is_empty()) {
        let active = active?;
        event.prevent_default();
        event.stop_propagation();

        if submenu_of(&active).is_some() {
            spawn_local(async move {
                open_submenu(active, true).await;
            });
        } else if let Some(click) = click_as(Some(event), true) {
            // A click, as of a pointer: it selects the item (`handle_click`), and whatever
            // else listens to clicks on the item — htmx, a link in it — hears of it too.
            // It carries the modifier keys of the key press, for the link of the item.
            active.dispatch_event(&click).ok();
        }
        return Some(());
    }

    // All other "printable" keys trigger type to select
    if let Some(key) = TypeaheadKey::new(&key) {
        // Don't block important key combos like CMD+R
        if keyboard.meta_key() || keyboard.ctrl_key() || keyboard.alt_key() {
            return Some(());
        }

        event.prevent_default();
        event.stop_propagation();

        let buffer = update_typeahead_buffer(&dropdown, key);

        for item in &items {
            if item_label(item).to_lowercase().starts_with(&buffer) {
                set_active_item(&dropdown, Some(item));
                close_submenus_outside(&dropdown, item);
                break;
            }
        }
    }

    Some(())
}
