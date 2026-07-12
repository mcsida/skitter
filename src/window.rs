use adw::prelude::*;
use adw::subclass::prelude::*;

use gtk::{gio, glib};

use crate::application::Skitter;
use crate::config::{APP_ID, PROFILE};

mod imp {
    use super::*;

    #[derive(Debug, gtk::CompositeTemplate)]
    #[template(resource = "/at/mcsida/Skitter/ui/window.ui")]
    pub struct SkitterWindow {
        #[template_child]
        pub header_bar: TemplateChild<adw::HeaderBar>,
        #[template_child]
        pub new_tab: TemplateChild<adw::TabButton>,
        #[template_child]
        pub search_entry: TemplateChild<gtk::Entry>,
        #[template_child]
        pub main_menu: TemplateChild<gtk::MenuButton>,
        #[template_child]
        pub tab_bar: TemplateChild<adw::TabBar>,
        #[template_child]
        pub tab_view: TemplateChild<adw::TabView>,
        pub settings: gio::Settings,

    }

    impl Default for SkitterWindow {
        fn default() -> Self {
            Self {
                header_bar: TemplateChild::default(),
                new_tab: TemplateChild::default(),
                search_entry: TemplateChild::default(),
                main_menu: TemplateChild::default(),
                tab_bar: TemplateChild::default(),
                tab_view: TemplateChild::default(),
                settings: gio::Settings::new(*APP_ID),

            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SkitterWindow {
        const NAME: &'static str = "SkitterWindow";
        type Type = super::SkitterWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for SkitterWindow {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();

            // Devel Profile
            if *PROFILE == "Devel" {
                obj.add_css_class("devel");
            }

            // Load latest window state
            obj.load_window_size();
        }
    }

    impl WidgetImpl for SkitterWindow {}
    impl WindowImpl for SkitterWindow {
        // Save window state on delete event
        fn close_request(&self) -> glib::Propagation {
            if let Err(err) = self.obj().save_window_size() {
                tracing::warn!("Failed to save window state, {}", &err);
            }

            // Pass close request on to the parent
            self.parent_close_request()
        }
    }

    impl ApplicationWindowImpl for SkitterWindow {}
    impl AdwApplicationWindowImpl for SkitterWindow {}
}

glib::wrapper! {
    pub struct SkitterWindow(ObjectSubclass<imp::SkitterWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::ActionMap, gio::ActionGroup,
                    gtk::Root, gtk::Native, gtk::ShortcutManager,
                    gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SkitterWindow {
    pub fn new(app: &Skitter) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    fn save_window_size(&self) -> Result<(), glib::BoolError> {
        let imp = self.imp();

        let (width, height) = self.default_size();

        imp.settings.set_int("window-width", width)?;
        imp.settings.set_int("window-height", height)?;

        imp.settings
            .set_boolean("is-maximized", self.is_maximized())?;

        Ok(())
    }

    fn load_window_size(&self) {
        let imp = self.imp();

        let width = imp.settings.int("window-width");
        let height = imp.settings.int("window-height");
        let is_maximized = imp.settings.boolean("is-maximized");

        self.set_default_size(width, height);

        if is_maximized {
            self.maximize();
        }
    }
}
