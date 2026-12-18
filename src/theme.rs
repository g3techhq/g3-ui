//! Platform mode, color theme, and UI strings.
//!
//! - [`ComponentMode`] picks the platform look (iOS or Material Design).
//! - [`Theme`] holds the color tokens, written to the page as `--g3-color-*`
//!   custom properties.
//! - [`Strings`] holds every piece of text a component renders on its own, so
//!   an app can translate them.
//!
//! [`AppWrapper`](crate::AppWrapper) and [`ThemeProvider`] provide all three to
//! the components inside them.
use crate::state::use_synced_signal;
use cfg_if::cfg_if;
use dioxus::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU8, Ordering};

/// Platform styling mode, like Ionic's `mode` attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ComponentMode {
    /// Material Design: square corners, elevation shadows, uppercase labels.
    #[default]
    Md,
    /// iOS: rounded corners, hairline borders, translucent surfaces.
    Ios,
}

impl ComponentMode {
    /// The `data-g3-mode` attribute value the stylesheet keys on.
    pub fn as_str(self) -> &'static str {
        match self {
            ComponentMode::Md => "md",
            ComponentMode::Ios => "ios",
        }
    }

    /// Pick one of two values by mode. Used for mode-specific class names.
    pub(crate) fn pick<T>(self, ios: T, md: T) -> T {
        match self {
            ComponentMode::Ios => ios,
            ComponentMode::Md => md,
        }
    }
}

/// The shape of the surfaces, beside a [`Theme`]'s colors: a page gradient and
/// how cards are cut, edged, lit and blurred.
///
/// Every field is optional, and `None` keeps the platform default (a flat page,
/// 8px iOS or 4px Material corners, no border, the platform shadow). A set
/// field becomes a `--g3-*` custom property that the components read, so an app
/// can restyle every card without a CSS override. Like [`Theme`]'s colors,
/// the values are written as CSS unescaped; see
/// [Trusted values](Theme#trusted-values).
///
/// ```
/// use g3_ui::{Look, Theme};
///
/// let theme = Theme {
///     look: Look {
///         card_radius: Some("1.125rem".into()),
///         card_border: Some("1px solid var(--g3-color-border)".into()),
///         ..Look::default()
///     },
///     ..Theme::default_dark()
/// };
/// # let _ = theme;
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Look {
    /// The page background: CSS `<background>` image layers (gradients,
    /// usually), painted over `Theme::bg`. `--g3-page-background`.
    pub background: Option<String>,
    /// Corner radius of cards. `--g3-card-radius`.
    pub card_radius: Option<String>,
    /// The fill of solid accent surfaces (a primary `Button`), as a
    /// `background` value: a gradient from `--g3-color-accent` to
    /// `--g3-color-accent-secondary`, say. Other colors keep their own fill,
    /// and a disabled button its muted one. `--g3-accent-fill`.
    pub accent_fill: Option<String>,
    /// A card's border, as a `border` shorthand. `--g3-card-border`.
    pub card_border: Option<String>,
    /// A card's resting shadow, as a `box-shadow` value. `--g3-card-shadow`.
    pub card_shadow: Option<String>,
    /// An image layer drawn over a card's fill, such as a faint highlight
    /// gradient. `--g3-card-sheen`.
    pub card_sheen: Option<String>,
    /// A `backdrop-filter` for cards, to blur what shows through a translucent
    /// `Theme::card`. `--g3-card-backdrop-filter`.
    pub card_backdrop_filter: Option<String>,
}

/// Every custom property a [`Look`] can set.
pub(crate) const LOOK_PROPERTIES: [&str; 7] = [
    "--g3-page-background",
    "--g3-accent-fill",
    "--g3-card-radius",
    "--g3-card-border",
    "--g3-card-shadow",
    "--g3-card-sheen",
    "--g3-card-backdrop-filter",
];

impl Look {
    /// The custom properties this look sets, as `(name, value)` pairs. A
    /// property that is not set is left out, so the stylesheet's fallback
    /// applies.
    pub fn tokens(&self) -> Vec<(&'static str, String)> {
        let mut tokens = Vec::new();
        if let Some(layers) = &self.background {
            // The page color goes last: a background shorthand puts its color
            // in the final layer, and a gradient alone is see-through.
            tokens.push((
                "--g3-page-background",
                format!("{layers}, var(--g3-color-bg)"),
            ));
        }
        for (name, value) in [
            ("--g3-accent-fill", &self.accent_fill),
            ("--g3-card-radius", &self.card_radius),
            ("--g3-card-border", &self.card_border),
            ("--g3-card-shadow", &self.card_shadow),
            ("--g3-card-sheen", &self.card_sheen),
            ("--g3-card-backdrop-filter", &self.card_backdrop_filter),
        ] {
            if let Some(value) = value {
                tokens.push((name, value.clone()));
            }
        }
        tokens
    }

    /// Every look property as a declaration. With `reset`, the ones this look
    /// leaves unset are written as `initial`, which makes the stylesheet's
    /// fallback apply again: a nested provider then drops an outer look
    /// instead of inheriting it.
    fn declarations(&self, reset: bool) -> String {
        let set = self.tokens();
        let mut all: Vec<String> = set
            .iter()
            .map(|(name, value)| format!("{name}: {value};"))
            .collect();
        if reset {
            all.extend(
                LOOK_PROPERTIES
                    .iter()
                    .filter(|name| !set.iter().any(|(set_name, _)| set_name == *name))
                    .map(|name| format!("{name}: initial;")),
            );
        }
        all.join(" ")
    }

    /// Every look property under its scheme name (see [`scheme_property`]),
    /// for an adaptive theme's scheme rule. Unset ones are `initial`, so an
    /// outer adaptive shell's values never leak in.
    fn scheme_declarations(&self) -> String {
        let set = self.tokens();
        LOOK_PROPERTIES
            .iter()
            .map(|name| {
                let value = set
                    .iter()
                    .find(|(set_name, _)| set_name == name)
                    .map_or("initial", |(_, value)| value.as_str());
                format!("{}: {value};", scheme_property(name))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// The private name an adaptive shell's scheme rule writes a look property
/// under: `--g3-card-radius` becomes `--g3-scheme-card-radius`.
fn scheme_property(name: &str) -> String {
    format!("--g3-scheme-{}", name.trim_start_matches("--g3-"))
}

/// Whether a [`Theme`] is light, dark, or follows the system: its CSS
/// `color-scheme`, which native form controls and scrollbars follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ColorScheme {
    /// Light (`color-scheme: light`).
    #[default]
    Light,
    /// Dark (`color-scheme: dark`).
    Dark,
    /// The system's choice (`color-scheme: light dark`), as
    /// [`Theme::adaptive`] makes.
    Auto,
}

impl ColorScheme {
    /// The CSS `color-scheme` value.
    pub fn as_css(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Auto => "light dark",
        }
    }
}

/// Color tokens for g3-ui components.
///
/// Each field is any CSS color value and becomes a `--g3-color-*` custom
/// property: `accent` becomes `--g3-color-accent`, `text_secondary` becomes
/// `--g3-color-text-secondary`, and so on. Start from a preset and change the
/// fields you need:
///
/// ```
/// use g3_ui::Theme;
///
/// let brand = Theme::default_light().with_accent("#1f7a4d");
/// let night = Theme { bg: "#0b1020".into(), ..Theme::default_dark() };
/// # let _ = (brand, night);
/// ```
///
/// # Trusted values
///
/// Fields are written into the page as CSS without escaping: into an inline
/// `style`, and for an adaptive [`Look`] into a `<style>` rule. A value that
/// came from an end user could add declarations of its own or, with a `}`,
/// rules outside the app's element. Build user-chosen themes with
/// [`Theme::from_seeds`], which accepts only colors, or validate the values
/// first.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Theme {
    /// Brand color: primary buttons, selected controls, focus rings, links.
    /// Most tints in the stylesheet are mixed from it.
    pub accent: String,
    /// A second brand color, for gradients and highlights that run out of
    /// `accent` (see [`Look::accent_fill`]). Defaults to the accent itself, so
    /// it changes nothing until it is set.
    pub accent_secondary: String,
    /// Text and icons drawn on an `accent` fill.
    pub on_accent: String,
    /// Body text.
    pub text: String,
    /// De-emphasised text: descriptions, captions, timestamps.
    pub text_secondary: String,
    /// Least emphasis: placeholders, field labels, chevrons, inactive tabs.
    pub text_tertiary: String,
    /// The page background behind everything else.
    pub bg: String,
    /// A recessed background, such as list section headers.
    pub bg_secondary: String,
    /// Cards, list rows, headers, and tab bars.
    pub card: String,
    /// Raised surfaces that float above the page: dialogs and popovers.
    pub surface: String,
    /// Interactive fills: chips, avatars, unselected controls.
    pub control: String,
    /// Hairline borders and separators.
    pub border: String,
    /// Shadow color, including its alpha.
    pub shadow: String,
    /// Success states and confirmations.
    pub success: String,
    /// States that need attention.
    pub warning: String,
    /// Text and icons drawn on a `warning` fill. Warning is a light color,
    /// so this is usually dark.
    pub on_warning: String,
    /// Errors and destructive actions.
    pub danger: String,
    /// Light, dark, or following the system. Native form controls and
    /// scrollbars follow it.
    pub color_scheme: ColorScheme,
    /// Surface shape: page gradient and card styling. Defaults to the
    /// platform look. See [`Look`].
    pub look: Look,
    /// The look to use when the system is dark. Set by [`Theme::adaptive`]
    /// when its two themes' looks differ, because a gradient cannot be a
    /// `light-dark()` value; `look` then applies when the system is light.
    pub look_dark: Option<Look>,
}

impl Default for Theme {
    fn default() -> Self {
        Self::default_light()
    }
}

impl Theme {
    /// The built-in light theme. Page, cards, and controls are distinct greys
    /// rather than all white, so each elevation reads as its own surface.
    pub fn default_light() -> Self {
        Self {
            accent: "#0066d6".into(),
            accent_secondary: "#0066d6".into(),
            on_accent: "#ffffff".into(),
            text: "#111827".into(),
            text_secondary: "#555c68".into(),
            text_tertiary: "#5f6673".into(),
            bg: "#e9ebef".into(),
            bg_secondary: "#dfe2e8".into(),
            card: "#f7f8fa".into(),
            surface: "#f2f4f7".into(),
            control: "#e3e6eb".into(),
            border: "#c5cad3".into(),
            shadow: "rgba(15, 23, 42, 0.14)".into(),
            success: "#067647".into(),
            warning: "#f5b400".into(),
            on_warning: "#1f1a00".into(),
            danger: "#d92d20".into(),
            color_scheme: ColorScheme::Light,
            look: Look::default(),
            look_dark: None,
        }
    }

    /// The built-in dark theme, tuned separately from the light one rather
    /// than inverted.
    pub fn default_dark() -> Self {
        Self {
            // Light enough for 4.5:1 as text on cards, so fills carry dark text.
            accent: "#4ea3ff".into(),
            accent_secondary: "#4ea3ff".into(),
            on_accent: "#04162b".into(),
            text: "#ffffff".into(),
            text_secondary: "#d1d5db".into(),
            text_tertiary: "#a1a1aa".into(),
            bg: "#111827".into(),
            bg_secondary: "#0f172a".into(),
            card: "#1f2937".into(),
            surface: "#1f2937".into(),
            control: "rgba(255, 255, 255, 0.12)".into(),
            border: "rgba(255, 255, 255, 0.14)".into(),
            shadow: "rgba(0, 0, 0, 0.35)".into(),
            success: "#30d158".into(),
            warning: "#ffd60a".into(),
            on_warning: "#1f1a00".into(),
            danger: "#ff6b61".into(),
            color_scheme: ColorScheme::Dark,
            look: Look::default(),
            look_dark: None,
        }
    }

    /// A theme that follows the system light/dark setting, using CSS
    /// `light-dark()`. Every token switches with no re-render.
    ///
    /// ```
    /// use g3_ui::Theme;
    ///
    /// let theme = Theme::adaptive(Theme::default_light(), Theme::default_dark());
    /// assert_eq!(theme.color_scheme, g3_ui::ColorScheme::Auto);
    /// ```
    pub fn adaptive(light: Theme, dark: Theme) -> Self {
        let pair = |l: String, d: String| {
            if l == d {
                l
            } else {
                format!("light-dark({l}, {d})")
            }
        };
        Self {
            accent: pair(light.accent, dark.accent),
            accent_secondary: pair(light.accent_secondary, dark.accent_secondary),
            on_accent: pair(light.on_accent, dark.on_accent),
            text: pair(light.text, dark.text),
            text_secondary: pair(light.text_secondary, dark.text_secondary),
            text_tertiary: pair(light.text_tertiary, dark.text_tertiary),
            bg: pair(light.bg, dark.bg),
            bg_secondary: pair(light.bg_secondary, dark.bg_secondary),
            card: pair(light.card, dark.card),
            surface: pair(light.surface, dark.surface),
            control: pair(light.control, dark.control),
            border: pair(light.border, dark.border),
            shadow: pair(light.shadow, dark.shadow),
            success: pair(light.success, dark.success),
            warning: pair(light.warning, dark.warning),
            on_warning: pair(light.on_warning, dark.on_warning),
            danger: pair(light.danger, dark.danger),
            color_scheme: ColorScheme::Auto,
            look_dark: (light.look != dark.look).then(|| dark.look.clone()),
            look: light.look,
        }
    }

    /// The built-in presets, following the system light/dark setting.
    pub fn system() -> Self {
        Self::adaptive(Self::default_light(), Self::default_dark())
    }

    /// Return this theme with a different accent color. A second accent that
    /// was still the same as the accent follows it.
    pub fn with_accent(mut self, accent: impl Into<String>) -> Self {
        let accent = accent.into();
        if self.accent_secondary == self.accent {
            self.accent_secondary = accent.clone();
        }
        self.accent = accent;
        self
    }

    /// A whole theme generated from an accent and a page background, for
    /// example a color the user picked. Text reads at 4.5:1 on every surface,
    /// and an accent that would not is moved only as far as it must be. Use
    /// [`ThemeSeeds::generate`](crate::palette::ThemeSeeds::generate) to add a
    /// second accent or to learn what was moved; see
    /// [`palette`](crate::palette).
    ///
    /// ```
    /// use g3_ui::{Theme, ThemeSeeds};
    ///
    /// let theme = Theme::from_seeds(&ThemeSeeds::new("#1d4ed8", "#ffffff"))?;
    /// assert_eq!(theme.accent, "#1d4ed8");
    /// # Ok::<(), g3_ui::palette::InvalidSeed>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`InvalidSeed`](crate::palette::InvalidSeed) when a seed is not a hex
    /// or `rgb()` color.
    pub fn from_seeds(
        seeds: &crate::palette::ThemeSeeds,
    ) -> Result<Self, crate::palette::InvalidSeed> {
        seeds.generate().map(|generated| generated.theme)
    }

    /// Every token as `(custom property, value)` pairs, in declaration order.
    pub fn tokens(&self) -> Vec<(&'static str, &str)> {
        vec![
            ("--g3-color-accent", &self.accent),
            ("--g3-color-accent-secondary", &self.accent_secondary),
            ("--g3-color-on-accent", &self.on_accent),
            ("--g3-color-text", &self.text),
            ("--g3-color-text-secondary", &self.text_secondary),
            ("--g3-color-text-tertiary", &self.text_tertiary),
            ("--g3-color-bg", &self.bg),
            ("--g3-color-bg-secondary", &self.bg_secondary),
            ("--g3-color-card", &self.card),
            ("--g3-color-surface", &self.surface),
            ("--g3-color-control", &self.control),
            ("--g3-color-border", &self.border),
            ("--g3-color-shadow", &self.shadow),
            ("--g3-color-success", &self.success),
            ("--g3-color-warning", &self.warning),
            ("--g3-color-on-warning", &self.on_warning),
            ("--g3-color-danger", &self.danger),
        ]
    }

    /// Every token as CSS declarations for an inline `style` attribute.
    pub fn to_style_attr(&self) -> String {
        // A look that differs by scheme is written by `look_css` instead:
        // inline declarations would beat its `prefers-color-scheme` rule.
        let look = self
            .look_dark
            .is_none()
            .then(|| self.look.declarations(false));
        self.style_with_look(look.as_deref())
    }

    /// The inline style of an [`AppWrapper`](crate::AppWrapper) shell or a
    /// [`ThemeProvider`]. It names every look property, whatever the theme
    /// sets.
    ///
    /// Dioxus puts back any inline property a new `style` string leaves out,
    /// so a property dropped on a theme switch would keep the old theme's
    /// value. Unset ones are written as `initial`, which makes the
    /// stylesheet's fallback apply (and makes a nested shell drop the outer
    /// look rather than inherit it). An adaptive theme points each one at
    /// its scheme name, which `shell_look_css` sets per scheme.
    pub(crate) fn shell_style_attr(&self) -> String {
        let look = if self.look_dark.is_some() {
            LOOK_PROPERTIES
                .iter()
                .map(|name| format!("{name}: var({});", scheme_property(name)))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            self.look.declarations(true)
        };
        self.style_with_look(Some(&look))
    }

    fn style_with_look(&self, look: Option<&str>) -> String {
        let mut style = String::new();
        for (name, value) in self.tokens() {
            style.push_str(name);
            style.push_str(": ");
            style.push_str(value);
            style.push_str("; ");
        }
        style.push_str("color-scheme: ");
        style.push_str(self.color_scheme.as_css());
        style.push(';');
        if let Some(look) = look.filter(|look| !look.is_empty()) {
            style.push(' ');
            style.push_str(look);
        }
        style
    }

    /// A stylesheet for the element with `id`, when the look differs between
    /// light and dark ([`Theme::adaptive`]); `None` when `to_style_attr`
    /// already carries the whole look.
    pub fn look_css(&self, id: &str) -> Option<String> {
        let dark = self.look_dark.as_ref()?;
        Some(scheme_rule(
            id,
            &self.look.declarations(false),
            &dark.declarations(false),
        ))
    }

    /// The scheme rule for a shell styled by `shell_style_attr`: every look
    /// property under its scheme name, in both schemes.
    pub(crate) fn shell_look_css(&self, id: &str) -> Option<String> {
        let dark = self.look_dark.as_ref()?;
        Some(scheme_rule(
            id,
            &self.look.scheme_declarations(),
            &dark.scheme_declarations(),
        ))
    }
}

/// `light` on the element with `id`, and `dark` under a dark color scheme.
fn scheme_rule(id: &str, light: &str, dark: &str) -> String {
    let css =
        format!("#{id} {{ {light} }} @media (prefers-color-scheme: dark) {{ #{id} {{ {dark} }} }}");
    // Written as raw markup, so a value cannot close the element early.
    css.replace("</", "<\\/")
}

/// Text that components render on their own: accessible names, button labels,
/// status messages. English by default; provide a translated set through
/// [`AppWrapper`](crate::AppWrapper) or [`ThemeProvider`].
///
/// ```
/// use g3_ui::Strings;
///
/// let french = Strings {
///     cancel: "Annuler".into(),
///     confirm: "Confirmer".into(),
///     ..Strings::default()
/// };
/// # let _ = french;
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Strings {
    /// Accessible name of the controls that dismiss a sheet or dialog.
    pub close: String,
    /// Accessible name of a bottom sheet's drag handle.
    pub sheet_handle: String,
    /// Accessible name of a sheet that has no `aria_label`.
    pub sheet: String,
    /// Accessible name of a navigation drawer that has no `aria_label`.
    pub navigation_drawer: String,
    /// Accessible name of the primary navigation bar or rail.
    pub primary_navigation: String,
    /// Accessible name of the button that collapses an expanded nav rail.
    pub collapse_navigation: String,
    /// Accessible name of the button that expands a collapsed nav rail.
    pub expand_navigation: String,
    /// Announced while something loads.
    pub loading: String,
    /// Shown by `Content` when a child fails to render.
    pub load_error: String,
    /// Title of [`LoadFailed`](crate::LoadFailed).
    pub load_failed_title: String,
    /// Explanation under [`LoadFailed`](crate::LoadFailed)'s title.
    pub load_failed_message: String,
    /// [`LoadFailed`](crate::LoadFailed)'s retry button.
    pub retry: String,
    /// Pull-to-refresh prompt before the threshold.
    pub pull_to_refresh: String,
    /// Pull-to-refresh prompt past the threshold.
    pub release_to_refresh: String,
    /// Pull-to-refresh status while refreshing.
    pub refreshing: String,
    /// Cancel buttons.
    pub cancel: String,
    /// Confirm buttons.
    pub confirm: String,
    /// Accessible name of a toast's close button.
    pub dismiss: String,
    /// Accessible name of `InfoButton`.
    pub more_information: String,
    /// `Select` trigger text when nothing is selected.
    pub select_placeholder: String,
    /// Accessible name of clear buttons in inputs and search bars.
    pub clear: String,
    /// `BackButton` label.
    pub back: String,
    /// `Searchbar` placeholder.
    pub search: String,
    /// Shown in a searchable `Select` when nothing matches what was typed.
    pub no_matches: String,
    /// A searchable `Select`'s choice that takes the typed text as the value,
    /// with a `{text}` placeholder.
    pub use_typed: String,
    /// Accessible name of a swipe row's keyboard "show actions" control.
    pub show_actions: String,
    /// Accessible name of a reorder handle that was not given one.
    pub reorder: String,
    /// Read after a link that opens in a new tab.
    pub opens_in_new_tab: String,
    /// Month names, January first.
    pub months: Vec<String>,
    /// Abbreviated month names, January first.
    pub months_short: Vec<String>,
    /// Weekday names, Sunday first.
    pub weekdays: Vec<String>,
    /// One- or two-letter weekday headings for a calendar, Sunday first.
    pub weekdays_narrow: Vec<String>,
    /// The day a calendar week starts on: 0 for Sunday, 1 for Monday.
    pub first_weekday: u8,
    /// The morning half of a 12-hour clock.
    pub am: String,
    /// The afternoon half of a 12-hour clock.
    pub pm: String,
    /// Accessible name of the AM/PM control.
    pub day_period: String,
    /// Button that accepts a picker's choice.
    pub done: String,
    /// Accessible name of the calendar's previous-month button.
    pub previous_month: String,
    /// Accessible name of the calendar's next-month button.
    pub next_month: String,
    /// Title of the date picker dialog, and its placeholder.
    pub choose_date: String,
    /// Title of the time picker dialog, and its placeholder.
    pub choose_time: String,
    /// Accessible name of an hour column or dial.
    pub hour: String,
    /// Accessible name of a minute column or dial.
    pub minute: String,
    /// Accessible name of a day column.
    pub day: String,
    /// Accessible name of a month column.
    pub month: String,
    /// Accessible name of a year column, and of the calendar's year list.
    pub year: String,
    /// Accessible name of the button that switches a time picker to typing.
    pub type_time: String,
    /// Accessible name of the button that switches a time picker to its dial.
    pub pick_time_on_dial: String,
    /// Spoken text for a zero rating.
    pub rating_unrated: String,
    /// Spoken rating template with `{value}` and `{max}` placeholders.
    pub rating_value: String,
    /// Long date template: `{weekday}`, `{month}`, `{day}`, `{year}`.
    pub date_long: String,
    /// Short date template: `{month}`, `{day}`, `{year}`.
    pub date_short: String,
    /// Calendar heading template with `{month}` and `{year}`.
    pub date_month_year: String,
}

impl Default for Strings {
    fn default() -> Self {
        Self {
            close: "Close".into(),
            sheet_handle: "Drag to close".into(),
            sheet: "Sheet".into(),
            navigation_drawer: "Menu".into(),
            primary_navigation: "Primary navigation".into(),
            collapse_navigation: "Collapse navigation".into(),
            expand_navigation: "Expand navigation".into(),
            loading: "Loading".into(),
            load_error: "Something went wrong. Please try again.".into(),
            load_failed_title: "Couldn't load this".into(),
            load_failed_message: "Check your connection and try again.".into(),
            retry: "Try again".into(),
            pull_to_refresh: "Pull to refresh".into(),
            release_to_refresh: "Release to refresh".into(),
            refreshing: "Refreshing".into(),
            cancel: "Cancel".into(),
            confirm: "Confirm".into(),
            dismiss: "Dismiss".into(),
            more_information: "More information".into(),
            select_placeholder: "Select".into(),
            clear: "Clear".into(),
            back: "Back".into(),
            search: "Search".into(),
            no_matches: "No matches".into(),
            use_typed: "Use \u{201c}{text}\u{201d}".into(),
            show_actions: "Show actions".into(),
            reorder: "Reorder".into(),
            opens_in_new_tab: "(opens in a new tab)".into(),
            months: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .map(String::from)
            .to_vec(),
            months_short: [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]
            .map(String::from)
            .to_vec(),
            weekdays: [
                "Sunday",
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
            ]
            .map(String::from)
            .to_vec(),
            weekdays_narrow: ["S", "M", "T", "W", "T", "F", "S"]
                .map(String::from)
                .to_vec(),
            first_weekday: 0,
            am: "AM".into(),
            pm: "PM".into(),
            day_period: "AM or PM".into(),
            done: "Done".into(),
            previous_month: "Previous month".into(),
            next_month: "Next month".into(),
            choose_date: "Select date".into(),
            choose_time: "Select time".into(),
            hour: "Hour".into(),
            minute: "Minute".into(),
            day: "Day".into(),
            month: "Month".into(),
            year: "Year".into(),
            type_time: "Type a time".into(),
            pick_time_on_dial: "Pick a time on the clock".into(),
            rating_unrated: "Not rated".into(),
            rating_value: "{value} of {max} stars".into(),
            date_long: "{weekday}, {month} {day}, {year}".into(),
            date_short: "{month} {day}, {year}".into(),
            date_month_year: "{month} {year}".into(),
        }
    }
}

impl Strings {
    /// Strings from a translation lookup, English for every id it does not
    /// know. Plug in any translation system: a map, a Fluent bundle, or a
    /// server's catalog.
    ///
    /// `lookup` is called with one message id per piece of text, and returns
    /// `None` to keep the English default:
    ///
    /// - Each text field's id is its name, such as `"cancel"` or
    ///   `"sheet_handle"`.
    /// - List entries are the field name and a position counting from 1:
    ///   `"months_1"` is January, `"weekdays_1"` is Sunday, and the same goes
    ///   for `months_short` and `weekdays_narrow`.
    /// - `"first_weekday"` is a number, `0` for Sunday through `6`; anything
    ///   else keeps Sunday.
    /// - Templates keep their placeholders literally, so a translation of
    ///   `"rating_value"` still contains `{value}` and `{max}`.
    ///
    /// ```
    /// use g3_ui::Strings;
    /// use std::collections::HashMap;
    ///
    /// let spanish = HashMap::from([
    ///     ("cancel", "Cancelar"),
    ///     ("months_1", "enero"),
    ///     ("first_weekday", "1"),
    ///     ("rating_value", "{value} de {max} estrellas"),
    /// ]);
    /// let strings = Strings::from_lookup(|id| spanish.get(id).map(|text| text.to_string()));
    /// assert_eq!(strings.cancel, "Cancelar");
    /// assert_eq!(strings.months[0], "enero");
    /// assert_eq!(strings.first_weekday, 1);
    /// assert_eq!(strings.confirm, "Confirm");
    /// ```
    ///
    /// With [dioxus-i18n](https://crates.io/crates/dioxus-i18n), build the
    /// strings in a memo, so they rebuild when the language changes, and pass
    /// them to the app shell. Prefixing the ids keeps them apart from the
    /// app's own messages. In Fluent, a literal brace is written `{"{"}`, so
    /// `g3-rating_value = {"{"}value{"}"} de {"{"}max{"}"} estrellas`.
    ///
    /// ```ignore
    /// let strings = use_memo(|| {
    ///     Strings::from_lookup(|id| i18n().try_translate(&format!("g3-{id}")).ok())
    /// });
    /// rsx! { AppWrapper { strings: strings(), Router::<Route> {} } }
    /// ```
    pub fn from_lookup(mut lookup: impl FnMut(&str) -> Option<String>) -> Self {
        let mut strings = Self::default();
        // Exhaustive, so a new field is a compile error here until it has an
        // id, and a field named here but not looked up is an unused variable.
        let Self {
            close,
            sheet_handle,
            sheet,
            navigation_drawer,
            primary_navigation,
            collapse_navigation,
            expand_navigation,
            loading,
            load_error,
            load_failed_title,
            load_failed_message,
            retry,
            pull_to_refresh,
            release_to_refresh,
            refreshing,
            cancel,
            confirm,
            dismiss,
            more_information,
            select_placeholder,
            clear,
            back,
            search,
            no_matches,
            use_typed,
            show_actions,
            reorder,
            opens_in_new_tab,
            months,
            months_short,
            weekdays,
            weekdays_narrow,
            first_weekday,
            am,
            pm,
            day_period,
            done,
            previous_month,
            next_month,
            choose_date,
            choose_time,
            hour,
            minute,
            day,
            month,
            year,
            type_time,
            pick_time_on_dial,
            rating_unrated,
            rating_value,
            date_long,
            date_short,
            date_month_year,
        } = &mut strings;
        macro_rules! look_up {
            ($($field:ident),* $(,)?) => {
                $(
                    if let Some(text) = lookup(stringify!($field)) {
                        *$field = text;
                    }
                )*
            };
        }
        look_up!(
            close,
            sheet_handle,
            sheet,
            navigation_drawer,
            primary_navigation,
            collapse_navigation,
            expand_navigation,
            loading,
            load_error,
            load_failed_title,
            load_failed_message,
            retry,
            pull_to_refresh,
            release_to_refresh,
            refreshing,
            cancel,
            confirm,
            dismiss,
            more_information,
            select_placeholder,
            clear,
            back,
            search,
            no_matches,
            use_typed,
            show_actions,
            reorder,
            opens_in_new_tab,
            am,
            pm,
            day_period,
            done,
            previous_month,
            next_month,
            choose_date,
            choose_time,
            hour,
            minute,
            day,
            month,
            year,
            type_time,
            pick_time_on_dial,
            rating_unrated,
            rating_value,
            date_long,
            date_short,
            date_month_year,
        );
        for (name, list) in [
            ("months", months),
            ("months_short", months_short),
            ("weekdays", weekdays),
            ("weekdays_narrow", weekdays_narrow),
        ] {
            for (index, item) in list.iter_mut().enumerate() {
                if let Some(text) = lookup(&format!("{name}_{}", index + 1)) {
                    *item = text;
                }
            }
        }
        if let Some(weekday) = lookup("first_weekday")
            .and_then(|text| text.trim().parse::<u8>().ok())
            .filter(|weekday| *weekday < 7)
        {
            *first_weekday = weekday;
        }
        strings
    }
}

/// Mode, theme, and strings as reactive context. Signals rather than plain
/// values, because reading context is not a subscription: a component whose
/// props did not change would otherwise never see a new mode or theme.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Ambient {
    pub mode: Signal<ComponentMode>,
    pub theme: Signal<Theme>,
    pub strings: Signal<Strings>,
}

/// Resolve and publish what a provider hands down: its own props first, then
/// an enclosing provider's values, then the defaults.
///
/// The enclosing provider is looked up once, in `use_hook`:
/// `try_consume_context` searches the current scope first, so on later renders
/// a provider would find its own value instead.
pub(crate) fn use_provide_ambient(
    mode: Option<ComponentMode>,
    theme: Option<Theme>,
    strings: Option<Strings>,
) -> (ComponentMode, Theme) {
    let parent_context = use_hook(try_consume_context::<Signal<Ambient>>);
    let parent = parent_context.map(|context| context());
    let mode = use_provider_state(mode, parent.map(|p| p.mode), get_mode);
    let theme = use_provider_state(theme, parent.map(|p| p.theme), Theme::default);
    let strings = use_provider_state(strings, parent.map(|p| p.strings), Strings::default);
    crate::state::provide_live_context(Ambient {
        mode,
        theme,
        strings,
    });
    (mode(), theme())
}

/// Explicit props seed isolated state. Only changed props replace hook edits;
/// an omitted prop shares the parent's handle, or owns default state at the root.
fn use_provider_state<T: Clone + PartialEq + 'static>(
    value: Option<T>,
    inherited: Option<Signal<T>>,
    default: impl FnOnce() -> T,
) -> Signal<T> {
    let prop = use_synced_signal(value.clone());
    let mut local = use_signal(|| value.clone().unwrap_or_else(default));
    let previous = use_hook(|| Rc::new(RefCell::new(value.clone())));
    use_effect(move || {
        let next = prop();
        if next == *previous.borrow() {
            return;
        }
        *previous.borrow_mut() = next.clone();
        if let Some(value) = next
            && *local.peek() != value
        {
            local.set(value);
        }
    });
    if value.is_some() {
        local
    } else {
        inherited.unwrap_or(local)
    }
}

fn ambient() -> Option<Ambient> {
    try_consume_context::<Signal<Ambient>>().map(|context| context())
}

/// Read or change the nearest provider's theme.
///
/// Returns shared writable state: read with `theme()` or `theme.read()`, replace
/// with `theme.set(...)`, or edit fields with `theme.write()`. Reading subscribes
/// the component to changes. Writes update the provider's CSS and other readers.
/// A provider with an explicit theme isolates its descendants; a provider with
/// no theme override shares its parent's signal. Changed `theme` props replace
/// the current value. Outside a provider, owns a local default theme.
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// #[component]
/// fn GreenAccentButton() -> Element {
///     let mut theme = use_theme();
///     rsx! {
///         Button { onclick: move |_| theme.write().accent = "#16a34a".into(),
///             "Use green accent"
///         }
///     }
/// }
/// ```
pub fn use_theme() -> Signal<Theme> {
    let provider = ambient();
    // Allocate fallback state only outside a provider. Read the live context
    // every render so adding/removing a subtree override changes the handle.
    let fallback = use_hook(|| {
        provider.map_or_else(|| Signal::new(Theme::default()), |provider| provider.theme)
    });
    provider.map_or(fallback, |provider| provider.theme)
}

/// Read or change the nearest provider's platform mode.
///
/// Returns a shared writable signal, like [`use_theme`]. Use `mode()` to read,
/// `mode.set(ComponentMode::Ios)` or `*mode.write() = ComponentMode::Ios` to
/// change it. Components with an explicit mode prop keep their override.
/// Outside a provider, owns local state initialized from [`get_mode`].
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// #[component]
/// fn ModeSwitch() -> Element {
///     let mut mode = use_mode();
///     rsx! { Button { onclick: move |_| *mode.write() = ComponentMode::Ios, "iOS" } }
/// }
/// ```
pub fn use_mode() -> Signal<ComponentMode> {
    let provider = ambient();
    let fallback =
        use_hook(|| provider.map_or_else(|| Signal::new(get_mode()), |provider| provider.mode));
    provider.map_or(fallback, |provider| provider.mode)
}

/// Read or change the nearest provider's component labels.
///
/// Returns a shared writable signal, like [`use_theme`]. Read with `strings()`
/// or `strings.read()`, edit with `strings.write().cancel = "Cancelar".into()`,
/// or replace with `strings.set(...)`. Outside a provider, owns local English
/// defaults. Application copy is translated separately from component labels.
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// #[component]
/// fn TranslateCancel() -> Element {
///     let mut strings = use_strings();
///     rsx! { Button { onclick: move |_| strings.write().cancel = "Cancelar".into(),
///         "Spanish labels"
///     } }
/// }
/// ```
pub fn use_strings() -> Signal<Strings> {
    let provider = ambient();
    let fallback = use_hook(|| {
        provider.map_or_else(
            || Signal::new(Strings::default()),
            |provider| provider.strings,
        )
    });
    provider.map_or(fallback, |provider| provider.strings)
}

/// Resolve a component's mode: its own `mode` prop, then the nearest provider,
/// then the global mode. Subscribes the calling component to mode changes.
pub fn use_component_mode(mode: Option<ComponentMode>) -> ComponentMode {
    mode.or_else(|| ambient().map(|a| (a.mode)()))
        .unwrap_or_else(get_mode)
}

/// The mode [`set_mode`] chose: 0 for none yet, else 1 + the mode. One for
/// the whole process, so a server that sets it in `main` sees it on every
/// worker thread.
static GLOBAL_MODE: AtomicU8 = AtomicU8::new(0);

/// Set the mode used by components with no `mode` prop and no provider.
///
/// In an app rendered on a server, pass `mode` to
/// [`AppWrapper`](crate::AppWrapper) instead: the server cannot see the
/// device, so a mode detected in the browser would differ from the one the
/// server rendered, and hydration keeps the server's.
///
/// With the `transitions` feature it also sets g3-route-transitions'
/// [`Platform`](g3_route_transitions::Platform) to match, so screens drawn in
/// one mode animate with that mode's motion.
pub fn set_mode(mode: ComponentMode) {
    let code = match mode {
        ComponentMode::Md => 1,
        ComponentMode::Ios => 2,
    };
    GLOBAL_MODE.store(code, Ordering::Relaxed);
    #[cfg(feature = "transitions")]
    g3_route_transitions::set_platform(match mode {
        ComponentMode::Ios => g3_route_transitions::Platform::Ios,
        ComponentMode::Md => g3_route_transitions::Platform::Material,
    });
}

/// The global mode: whatever [`set_mode`] set, or else [`detect_platform_mode`].
pub fn get_mode() -> ComponentMode {
    match GLOBAL_MODE.load(Ordering::Relaxed) {
        1 => ComponentMode::Md,
        2 => ComponentMode::Ios,
        _ => detect_platform_mode(),
    }
}

/// Set the global mode to [`detect_platform_mode`].
pub fn init_auto_mode() {
    set_mode(detect_platform_mode());
}

/// The platform's native mode: iOS on iPhone and iPad (including their web
/// browsers), Material Design everywhere else.
pub fn detect_platform_mode() -> ComponentMode {
    cfg_if! {
        if #[cfg(target_os = "ios")] {
            ComponentMode::Ios
        } else if #[cfg(target_arch = "wasm32")] {
            detect_web_mode()
        } else {
            ComponentMode::Md
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn detect_web_mode() -> ComponentMode {
    let Some(window) = web_sys::window() else {
        return ComponentMode::Md;
    };
    let navigator = window.navigator();
    let user_agent = navigator.user_agent().unwrap_or_default().to_lowercase();
    let platform = navigator.platform().unwrap_or_default().to_lowercase();
    let is_iphone = user_agent.contains("iphone") || user_agent.contains("ipod");
    // iPadOS reports itself as a Mac; touch support gives it away.
    let is_ipad = user_agent.contains("ipad")
        || (platform.contains("mac")
            && navigator.max_touch_points() > 1
            && user_agent.contains("safari"));
    if is_iphone || is_ipad {
        ComponentMode::Ios
    } else {
        ComponentMode::Md
    }
}

/// Join a component's own classes with a caller's `class` prop.
pub fn merge_classes(base: impl AsRef<str>, class: Option<&str>) -> String {
    let base = base.as_ref().trim();
    let class = class.unwrap_or_default().trim();
    match (base.is_empty(), class.is_empty()) {
        (true, true) => String::new(),
        (true, false) => class.to_string(),
        (false, true) => base.to_string(),
        (false, false) => format!("{base} {class}"),
    }
}

/// Build a class list from parts, skipping empty ones.
pub(crate) fn classes<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for part in parts.into_iter().map(str::trim).filter(|p| !p.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

/// Apply a mode, theme, and strings to everything inside, without the app
/// layout that [`AppWrapper`](crate::AppWrapper) adds.
///
/// Renders a `display: contents` element that carries the theme's custom
/// properties, so it adds no box of its own. Props left unset are inherited
/// from an enclosing provider.
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// # fn demo() -> Element {
/// rsx! {
///     ThemeProvider { theme: Theme::default_dark(),
///         Button { "Dark button" }
///     }
/// }
/// # }
/// ```
#[component]
pub fn ThemeProvider(
    /// Platform look for this subtree. Seeds isolated writable [`use_mode`]
    /// state; omit to share the enclosing provider's mode.
    mode: Option<ComponentMode>,
    /// Color tokens for this subtree. An explicit value seeds an isolated
    /// writable theme; later prop changes replace it. Omit to share the
    /// enclosing provider's writable theme.
    theme: Option<Theme>,
    /// Component text for this subtree. Seeds isolated writable [`use_strings`]
    /// state; omit to share the enclosing provider's labels.
    strings: Option<Strings>,
    children: Element,
) -> Element {
    let (mode, theme) = use_provide_ambient(mode, theme, strings);
    let id = crate::state::use_element_id("theme", None);
    // A provider inside an app replaces its look entirely rather than adding
    // to it, as it does the colors.
    let look_css = theme.shell_look_css(&id);

    rsx! {
        div {
            id,
            class: "g3-theme-provider",
            style: theme.shell_style_attr(),
            "data-g3-mode": mode.as_str(),
            if let Some(css) = look_css {
                style { dangerous_inner_html: css }
            }
            {children}
        }
    }
}
