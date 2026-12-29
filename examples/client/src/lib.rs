use hypertext::prelude::{GlobalAttributes, HtmxAttributes, hypertext_elements};
use hypertext::{Renderable, RenderableExt, rsx};
use iconic::fontawesome;
use wasm_bindgen::prelude::*;
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::access::{CastToElement, CastToHtmlElement};
use web_sys::Event;
use wingy_hypertext::appearance::Appearance::*;
use wingy_hypertext::attributes::CommonAttributeSetters;
use wingy_hypertext::class::{
    BORDER_END, CLUSTER, FLANK, GAP_XL, GAP_XS, GRID, HEADING_M, HEADING_S, ICON, PAGE_MENU_NAV, SIZE_SMALL, SPLIT,
    STACK, START,
};
use wingy_hypertext::component::button::Button;
use wingy_hypertext::component::color_scheme_selector::ColorSchemeSelector;
use wingy_hypertext::layout::page::{Page, PageBody, PageMenu, PageNavigationToggle};
use wingy_hypertext::link::LinkSetters;
use wingy_hypertext::link::Target::*;
use wingy_hypertext::variant::Variant::*;
use wingy_hypertext_web::component::callout::listen_close_callout;
use wingy_hypertext_web::component::checkbox::init_checkboxes;
use wingy_hypertext_web::component::color_scheme_selector::{
    init_color_scheme_selectors, listen_color_scheme_selector,
};
use wingy_hypertext_web::component::dropdown::{init_dropdowns, listen_dropdowns};
use wingy_hypertext_web::component::file_input::{init_file_inputs, listen_file_inputs};
use wingy_hypertext_web::component::rating::listen_ratings;
use wingy_hypertext_web::component::select::{init_selects, listen_selects};
use wingy_hypertext_web::component::slider::{init_sliders, listen_sliders};
use wingy_hypertext_web::component::tag::listen_remove_tags;
use wingy_hypertext_web::component::tag_input::{init_tag_inputs, listen_tag_inputs};
use wingy_hypertext_web::component::textarea::{init_textareas, listen_textareas};
use wingy_hypertext_web::component::tooltip::{init_tooltips, listen_tooltips};
use wingy_hypertext_web::helper::animation::init_animations;
use wingy_hypertext_web::helper::popup::{init_popups, listen_popups};
use wingy_hypertext_web::layout::accordion::{init_accordions, listen_accordions};
use wingy_hypertext_web::layout::details::{init_details, listen_details};
use wingy_hypertext_web::layout::dialog::{init_dialogs, listen_dialogs};
use wingy_hypertext_web::layout::divider::init_dividers;
use wingy_hypertext_web::layout::drawer::{init_drawers, listen_drawers};
use wingy_hypertext_web::util::announce::listen_announcements;
use wingy_hypertext_web::util::event;
use wingy_hypertext_web::util::form::listen_forms;
use wingy_hypertext_web::{
    init_code_examples, init_page_element, init_scroll_to_anchor, listen_click_actions, listen_code_examples,
    listen_page, register_copy_action,
};

pub mod component;
pub mod helper;
pub mod layout;

/// One-time wiring: register actions and listeners.
#[wasm_bindgen]
pub fn init() {
    register_copy_action();
    listen_color_scheme_selector();
    init_code_examples();
    listen_code_examples();
    listen_click_actions();
    listen_close_callout();
    listen_dropdowns();
    listen_forms();
    listen_announcements();
    listen_file_inputs();
    listen_selects();
    listen_tag_inputs();
    listen_ratings();
    listen_sliders();
    listen_textareas();
    listen_tooltips();
    listen_popups();
    listen_remove_tags();
    listen_details();
    listen_accordions();
    listen_drawers();
    listen_page();
    listen_dialogs();
    helper::animation::listen_animation_overview();
    helper::popup::listen_popup_overview();
    listen_removable_demo();
    layout::drawer::listen_drawer_overview();
    layout::accordion::listen_accordion_overview();
    layout::dialog::listen_dialog_overview();
    component::dropdown::listen_dropdown_overview();
    component::file_input::listen_file_input_overview();
    component::radio_group::listen_radio_group_overview();
    component::rating::listen_rating_overview();
    component::slider::listen_slider_overview();
    component::tooltip::listen_tooltip_overview();
    component::tag_input::listen_tag_input_overview();
}

/// Re-initialization run after every htmx settle.
#[wasm_bindgen]
pub fn reinit() {
    init_page_element();
    init_scroll_to_anchor();
    init_dropdowns();
    init_file_inputs();
    init_color_scheme_selectors();
    init_checkboxes();
    init_selects();
    init_tag_inputs();
    init_sliders();
    init_popups();
    init_textareas();
    init_tooltips();
    init_animations();
    init_details();
    init_accordions();
    init_drawers();
    init_dialogs();
    init_dividers();
    helper::animation::init_animation_overview();
    helper::popup::init_popup_overview();
}

#[wasm_bindgen]
pub fn request(route_path: &str) -> String {
    main_section(route_path).render().into_inner()
}

fn main_section(route_path: &str) -> impl Renderable {
    let parts: Vec<_> = route_path.split('#').collect();
    let path = parts.first().map(|path| path.trim_matches('/')).unwrap_or_default();

    rsx! {
        @match path {
            "accordion" => (layout::accordion::overview()),
            "animation" => (helper::animation::overview()),
            "badge" => (component::badge::overview()),
            "button" => (component::button::overview()),
            "button-group" => (component::button_group::overview()),
            "callout" => (component::callout::overview()),
            "card" => (layout::card::overview()),
            "checkbox" => (component::checkbox::overview()),
            "checkbox-group" => (component::checkbox_group::overview()),
            "color-scheme-selector" => (component::color_scheme_selector::overview()),
            "copy-button" => (component::copy_button::overview()),
            "details" => (layout::details::overview()),
            "dialog" => (layout::dialog::overview()),
            "divider" => (layout::divider::overview()),
            "dropdown" => (component::dropdown::overview()),
            "drawer" => (layout::drawer::overview()),
            "file-input" => (component::file_input::overview()),
            "input" => (component::input::overview()),
            "popup" => (helper::popup::overview()),
            "radio" => (component::radio::overview()),
            "radio-group" => (component::radio_group::overview()),
            "rating" => (component::rating::overview()),
            "select" => (component::select::overview()),
            "slider" => (component::slider::overview()),
            "switch" => (component::switch::overview()),
            "tag" => (component::tag::overview()),
            "tag-input" => (component::tag_input::overview()),
            "textarea" => (component::textarea::overview()),
            "tooltip" => (component::tooltip::overview()),
            _ => {},
        }
    }
}

pub fn listen_removable_demo() {
    let document = dom::existing::document();

    document.add_steady_event_listener(event::CLOSE, |event| {
        handle_close(&event);
    });
    document.add_steady_event_listener(event::REMOVE, |event| {
        handle_close(&event);
    });
}

fn handle_close(event: &Event) -> Option<()> {
    let element = event.target()?.maybe_into_element()?;
    element.closest(".removable").ok()??;

    let element = element.maybe_into_html()?;
    element.style().set_property("opacity", "0").ok();

    dom::set_timeout(
        move || {
            element.style().set_property("opacity", "1").ok();
        },
        2000,
    )
    .ok()
    .map(drop)
}

#[wasm_bindgen]
pub fn render_root(url_path: &str) -> String {
    rsx! {
        <Page navigation=true>
            <header class=SPLIT>
                <div class=CLUSTER>
                    <PageNavigationToggle/>
                    <span class=ICON style="color: var(--wa-color-brand-fill-loud); font-size: 1.5em; --rotate-angle: 0deg;">
                        (fontawesome::solid::PuzzlePiece)
                    </span>
                    <span id="brand-name" class=(HEADING_M, " ", "wa-desktop-only")>"Wingy Hypertext"</span>
                    <a href="#">"Example Link"</a>
                </div>
                <div class=(CLUSTER, " ", GAP_XS)>
                    <ColorSchemeSelector />
                    <Button variant=Brand appearance=Accent class=SIZE_SMALL href="https://github.com/XX/wingy-hypertext" target=Blank>
                        <span class=(START, " ", ICON)>
                            (fontawesome::brand::Github)
                        </span>
                        "GitHub"
                    </Button>
                </div>
            </header>
            <PageBody>
                <PageMenu>
                    <nav class=(PAGE_MENU_NAV, " ", BORDER_END)>
                        <div class=FLANK><span class=HEADING_M>"Components"</span></div>
                    </nav>
                    <nav class=(PAGE_MENU_NAV, " ", BORDER_END)>
                        <a
                            class=FLANK
                            href="/badge"
                            hx-get="/badge"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Badge"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/button"
                            hx-get="/button"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Button"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/button-group"
                            hx-get="/button-group"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Button Group"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/callout"
                            hx-get="/callout"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Callout"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/checkbox"
                            hx-get="/checkbox"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Checkbox"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/checkbox-group"
                            hx-get="/checkbox-group"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Checkbox Group"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/color-scheme-selector"
                            hx-get="/color-scheme-selector"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Color Scheme Selector"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/copy-button"
                            hx-get="/copy-button"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Copy Button"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/dropdown"
                            hx-get="/dropdown"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Dropdown"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/file-input"
                            hx-get="/file-input"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"File Input"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/input"
                            hx-get="/input"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Input"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/radio"
                            hx-get="/radio"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Radio"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/radio-group"
                            hx-get="/radio-group"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Radio Group"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/rating"
                            hx-get="/rating"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Rating"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/select"
                            hx-get="/select"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Select"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/slider"
                            hx-get="/slider"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Slider"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/switch"
                            hx-get="/switch"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Switch"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/tag"
                            hx-get="/tag"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Tag"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/tag-input"
                            hx-get="/tag-input"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Tag Input"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/textarea"
                            hx-get="/textarea"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Textarea"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/tooltip"
                            hx-get="/tooltip"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Tooltip"</span>
                        </a>
                    </nav>
                    <nav class=(PAGE_MENU_NAV, " ", BORDER_END)>
                        <div class=FLANK><span class=HEADING_M>"Layouts"</span></div>
                    </nav>
                    <nav class=(PAGE_MENU_NAV, " ", BORDER_END)>
                        <a
                            class=FLANK
                            href="/accordion"
                            hx-get="/accordion"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Accordion"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/card"
                            hx-get="/card"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Card"</span>
                        </a>
                        <a class=FLANK href="#"><span>"Code Example"</span></a>
                        <a
                            class=FLANK
                            href="/details"
                            hx-get="/details"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Details"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/dialog"
                            hx-get="/dialog"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Dialog"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/divider"
                            hx-get="/divider"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Divider"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/drawer"
                            hx-get="/drawer"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Drawer"</span>
                        </a>
                        <a class=FLANK href="#"><span>"Page"</span></a>
                    </nav>
                    <nav class=(PAGE_MENU_NAV, " ", BORDER_END)>
                        <div class=FLANK><span class=HEADING_M>"Helpers"</span></div>
                    </nav>
                    <nav class=PAGE_MENU_NAV>
                        <a
                            class=FLANK
                            href="/animation"
                            hx-get="/animation"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Animation"</span>
                        </a>
                        <a
                            class=FLANK
                            href="/popup"
                            hx-get="/popup"
                            hx-target=".main-content"
                            hx-swap="innerHTML"
                            hx-push-url="true"
                        >
                            <span>"Popup"</span>
                        </a>
                    </nav>
                </PageMenu>
                <main class="main-content">
                    (main_section(url_path))
                </main>
                <aside>
                </aside>
            </PageBody>
            <footer class=(GRID, " ", GAP_XL)>
                <div class=CLUSTER style="flex-wrap: nowrap">
                    <span class=ICON>
                        (fontawesome::solid::PuzzlePiece)
                    </span>
                    <span id="brand-name" class=HEADING_M>"Wingy Hypertext"</span>
                </div>
                <div class=STACK>
                    <h3 class=HEADING_S>Our Work</h3>
                    <a href="#">Habitat Restoration</a>
                    <a href="#">Migration Science</a>
                    <a href="#">Advocacy</a>
                </div>
                <div class=STACK>
                    <h3 class=HEADING_S>About Us</h3>
                    <a href="#">Our History</a>
                    <a href="#">Leadership</a>
                    <a href="#">Fiscal Reports</a>
                </div>
                <div class=STACK>
                    <h3 class=HEADING_S>Discover</h3>
                    <a href="#">Field Guides</a>
                    <a href="#">Photo Search</a>
                    <a href="#">Gear and Resources</a>
                </div>
                <div class=STACK>
                    <h3 class=HEADING_S>Get Involved</h3>
                    <a href="#">Adopt a Bird</a>
                    <a href="#">Your Local Audubon</a>
                    <a href="#">Youth Audubon Camps</a>
                </div>
            </footer>
        </Page>
    }
    .render()
    .into_inner()
}
