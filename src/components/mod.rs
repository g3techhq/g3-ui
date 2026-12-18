//! Every component, in a flat module tree.
mod accordion;

mod action_sheet;

mod alert;

mod app_wrapper;

mod avatar;

mod back_button;

mod badge;

mod bottom_sheet;

mod button;

mod calendar;

mod card;

mod checkbox;

mod chip;

mod clock;

pub(crate) mod color;

mod confirm_modal;

mod content;

mod date_picker;

mod datetime;

#[cfg(feature = "playground")]
mod demo_app;

mod divider;

mod empty_state;

mod fab;

mod field;
mod filter_checklist;
mod filter_select;

mod gesture;

mod header;

mod hscroll;

mod infinite_scroll;

mod info_button;

mod keyboard;

mod layout;

mod list;

mod media;

mod modal;

pub(crate) mod nav;

mod navigation_drawer;

pub(crate) mod overlay;

mod overlay_host;

mod page;

mod picker;

mod popover;

pub(crate) mod pressable;

mod progress;

mod radio;

mod range;

mod rating;

mod refresher;

mod reorder;

mod responsive;

mod script;

mod searchbar;

mod segment;

mod select;

mod sheet;

mod shelf;

mod side_sheet;

mod skeleton;

mod spinner;

mod swipe;

mod tab_layout;

mod table;

mod tabs;

mod text;

mod time_picker;

mod toast;

mod toggle;

mod wheel;

pub use accordion::{AccordionGroup, AccordionItem};
pub use action_sheet::{ActionSheet, ActionSheetButton};
pub use alert::{Alert, AlertButton, AlertButtonRole, AlertInput, AlertResult};
pub use app_wrapper::{AppWrapper, ShellSize, use_shell_size};
pub use avatar::{Avatar, AvatarSize};
pub use back_button::BackButton;
pub use badge::Badge;
pub use bottom_sheet::BottomSheet;
pub use button::{Button, ButtonExpand, ButtonFill, ControlSize};
pub use calendar::Calendar;
pub use card::{Card, CardVariant};
pub use checkbox::{Checkbox, ControlLabelPlacement};
pub use chip::Chip;
pub use color::Color;
pub use confirm_modal::ConfirmModal;
pub use content::{Content, ContentWidth};
pub use date_picker::{DatePicker, PickerStyle};
pub use datetime::{CalendarDate, HourCycle, ParseDateTimeError, TimeOfDay};
pub use divider::{Divider, DividerOrientation};
pub use empty_state::{EmptyState, LoadFailed};
pub use fab::{Fab, FabButton, FabHorizontal, FabList, FabListSide, FabMenu, FabSize, FabVertical};
pub use filter_checklist::FilterChecklist;
pub use filter_select::FilterSelect;

#[cfg(test)]
pub(crate) use field::within_typing_limits as field_limits;
pub use field::{Input, InputType, TextArea};
pub(crate) use header::HeaderToolbarContext;
pub use header::{Header, Toolbar};
pub use infinite_scroll::{InfiniteScroll, InfiniteScrollEdge};
pub use info_button::InfoButton;
pub use layout::{Grid, GridColumns, Space, Stack, StackAlign, StackJustify};
pub use list::{Item, ItemDetail, List, ListHeader, ListLines, ListVariant};
pub use media::{Img, ImgFit, Tooltip, TooltipPlacement};
pub use modal::{Modal, ModalRole, ModalSize};
#[cfg(test)]
pub(crate) use nav::route_is_current;
pub use nav::{
    AdaptiveNav, AdaptiveNavCompact, NavBar, NavBarStyle, NavItem, NavItemGroup, NavRail,
    NavRailBehavior,
};
pub use navigation_drawer::NavigationDrawer;
pub use overlay::{OverlayController, use_overlay_controller};
pub use overlay_host::{
    ActionSheetOptions, ActionSheets, AlertOptions, Alerts, ToastAction, ToastId, ToastOptions,
    Toaster, use_action_sheet, use_alert, use_toast,
};
pub use page::Page;
pub use picker::{Picker, PickerColumn};
pub use popover::{Menu, MenuItem, Popover, PopoverPlacement};
pub use pressable::{ButtonType, Destination};
pub use progress::Progress;
pub use radio::{Radio, RadioGroup};
pub use range::{Range, Stepper};
pub use rating::Rating;
pub use refresher::Refresher;
pub use reorder::{
    ReorderEvent, ReorderHandle, ReorderHandlePosition, ReorderItem, ReorderLayout, ReorderList,
};
pub use responsive::{
    AdaptiveLayout, LayoutScope, LayoutSize, PageLayout, PageLayoutOrder, use_layout_size,
};
pub use searchbar::Searchbar;
pub use segment::{SegmentButton, SegmentGroup};
pub use select::{Select, SelectOption, SelectWidth};
pub use sheet::{SheetBackdrop, SheetEdge, SideSheetBehavior, open_sheet_count};
pub use shelf::Shelf;
pub use side_sheet::SideSheet;
pub use skeleton::{Skeleton, SkeletonShape};
pub use spinner::{Spinner, SpinnerSize};
pub use swipe::{SwipeAction, SwipeBehavior, SwipeItem, SwipeSide, SwipeState};
pub use tab_layout::TabLayout;
pub use table::{
    ColumnAlign, SortDirection, SortHeader, Table, TableAlign, TableDensity, TableLines,
    TableVariant,
};
pub use tabs::{Tab, TabList, TabPanel, Tabs};
pub use text::{HeadingLevel, Text, TextTone, TextVariant};
pub use time_picker::TimePicker;
pub use toast::{Toast, ToastDuration, ToastPosition};
pub use toggle::{Toggle, ToggleSize};

/// Declares the gallery: every module that registers a playground entry, in
/// the order the gallery lists them.
macro_rules! gallery {
    ($($module:ident),* $(,)?) => {
        pub(crate) fn component_descriptors() -> Vec<crate::ComponentDescriptor> {
            vec![$($module::DESCRIPTOR),*]
        }

        #[cfg(feature = "playground")]
        pub(crate) fn component_playground_demos() -> Vec<crate::ComponentPlaygroundDemo> {
            vec![demo_app::PLAYGROUND, $($module::PLAYGROUND),*]
        }
    };
}

gallery![
    responsive,
    app_wrapper,
    content,
    page,
    header,
    nav,
    navigation_drawer,
    button,
    fab,
    info_button,
    popover,
    field,
    select,
    filter_select,
    filter_checklist,
    checkbox,
    toggle,
    radio,
    range,
    searchbar,
    date_picker,
    time_picker,
    picker,
    card,
    list,
    layout,
    media,
    avatar,
    badge,
    chip,
    divider,
    progress,
    skeleton,
    empty_state,
    shelf,
    rating,
    table,
    reorder,
    spinner,
    accordion,
    segment,
    tabs,
    bottom_sheet,
    side_sheet,
    alert,
    confirm_modal,
    toast,
    refresher,
    infinite_scroll,
];
