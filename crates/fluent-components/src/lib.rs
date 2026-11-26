//! Fluent 2 components.
//!
//! Each component is a thin visual layer: behavior comes from `gpui-base`,
//! every color, radius and size comes from `fluent_core::spec`.

use gpui::actions;

actions!(
    fluent,
    [
        Dismiss,
        DismissAndFocusNext,
        DismissAndFocusPrev,
        FocusNext,
        FocusPrev,
        MenuNext,
        MenuPrev,
        MenuFirst,
        MenuLast,
        MenuActivate,
        MenuTabOut,
        MenuTabBackward,
        MenuSubmenuOpen,
        MenuSubmenuClose,
        MenuEscape,
        TabsNext,
        TabsPrev,
        TabsFirst,
        TabsLast,
        ComboboxNext,
        ComboboxPrev,
        ComboboxEscape,
        ComboboxTab,
        ComboboxTabBackward
    ]
);

/// Key context an overlay sets on the element that should receive [`Dismiss`].
///
/// A binding scoped to a context only fires while focus is inside an element
/// carrying that context, which keeps Escape from closing an overlay the user
/// is not interacting with.
pub const OVERLAY_KEY_CONTEXT: &str = "FluentOverlay";

/// Key context [`crate::FluentRoot`] sets so Tab order works inside it.
///
/// `gpui-base` binds `tab` to its own `Root` context, which only fires under its
/// own root view. Applications here mount [`crate::FluentRoot`] instead, so the
/// binding has to be repeated for a context that root actually carries.
pub const ROOT_KEY_CONTEXT: &str = "FluentRoot";

/// Key context a menu panel sets for its own navigation keys.
///
/// Arrow keys are only bound inside this context, so a menu does not take them
/// away from text fields elsewhere in the window.
pub const TABS_KEY_CONTEXT: &str = "FluentTabs";

pub const MENU_KEY_CONTEXT: &str = "FluentMenu";

/// Marker a Fluent text control sets when Tab should move focus instead of
/// editing the text. It is an ancestor context, so the binding must also name
/// gpui-base's deeper `Input` context to tie at that depth and win as the later
/// binding.
pub const TEXT_INPUT_NAVIGATE_KEY_CONTEXT: &str = "FluentTextInputNavigate";

/// Binding context for Tab/Shift+Tab on a text control in navigate mode.
pub const TEXT_INPUT_NAVIGATE_BINDING_CONTEXT: &str = "FluentTextInputNavigate > Input";

/// Key context a Combobox puts around its editor.
pub const COMBOBOX_KEY_CONTEXT: &str = "FluentCombobox";

/// Binding context for keys a Combobox has to take from gpui-base's text input.
///
/// Naming the deeper `Input` context ties with gpui-base's `MoveUp`/`MoveDown`,
/// Escape and Tab bindings. Register these after initializing gpui-base.
pub const COMBOBOX_BINDING_CONTEXT: &str = "FluentCombobox > Input";

pub mod accordion;
pub mod avatar;
pub mod avatar_group;
pub mod backdrop;
pub mod breadcrumb;
pub mod button;
pub mod card;
pub mod carousel;
mod circle;
pub mod combobox;
pub mod context_menu;
pub mod dialog;
pub mod feedback;
pub mod field;
pub mod icon;
pub(crate) mod identity;
mod inert;
pub mod input;
mod interaction;
pub mod menu;
pub mod misc;
pub mod motion;
pub mod popover;
pub mod root;
pub mod selection;
pub mod sheet;
pub mod split_button;
pub mod switch;
pub mod tabs;
pub mod textarea;
pub mod titlebar;
pub mod tooltip;

pub use accordion::{Accordion, AccordionItem, AccordionToggle};
pub use avatar::Avatar;
pub use avatar_group::AvatarGroup;
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use button::Button;
pub use card::{Card, CardFooter, CardHeader, CardPreview};
pub use carousel::Carousel;
pub use combobox::{Combobox, ComboboxOption};
pub use context_menu::ContextMenu;
pub use dialog::{AlertDialog, Dialog, DialogOpenChange};
pub use feedback::{
    Badge, BadgeIconPosition, CounterBadge, ProgressBar, Spinner, TooltipSurface, TooltipView,
};
pub use field::{Field, Label, ValidationMessage};
pub use fluent_core::spec::ControlSize;
pub use fluent_core::spec::accordion::AccordionSize;
pub use fluent_core::spec::avatar::{
    AvatarActive, AvatarActiveAppearance, AvatarColor, AvatarPalette, AvatarShape, AvatarSize,
    Presence,
};
pub use fluent_core::spec::button::{ButtonAppearance, ButtonShape, IconPosition};
pub use fluent_core::spec::card::{CardAppearance, CardOrientation};
pub use fluent_core::spec::carousel::{CarouselLayout, CarouselNavAppearance, CarouselNavType};
pub use fluent_core::spec::input::InputAppearance;
pub use fluent_core::spec::selection::CheckboxState;
pub use fluent_core::spec::textarea::TextareaAppearance;
pub use fluent_icons::{FluentIcon, IconStyle};
pub use icon::Icon;
pub use input::TextInput;
pub use menu::{
    Menu, MenuDropdown, MenuGroup, MenuHeader, MenuItem, MenuItemCheckbox, MenuItemRadio,
    MenuSeparator, MenuTrigger,
};
pub use misc::{Divider, Link};
pub use popover::Popover;
pub use root::FluentRoot;
pub use selection::{Checkbox, CheckboxGroup, Radio, RadioGroup};
pub use sheet::{Sheet, SheetOpenChange};
pub use split_button::SplitButton;
pub use switch::Switch;
pub use tabs::{TabItem, TabList};
pub use textarea::{Textarea, TextareaTabBehavior};
pub use titlebar::{TitleBar, TitleBarLabels};

#[cfg(test)]
mod input_selection_tests;
