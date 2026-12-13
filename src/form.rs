//! Forms: their fields, their settings, and the props the browser packages render.

use std::any::type_name;
use std::fmt;
use std::future::Future;
use std::sync::{Arc, OnceLock};

use laravel::http::{Method, Request};
use laravel::routing::RouteHandler;
use laravel::url::RouteParams;
use laravel::validation::ValidationError;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::config::Config;
use crate::data;
use crate::fields::{Field, Fieldset, Item};
use crate::http::handlers::{remote_searches, step_validations};
use crate::validation::{FieldRules, PendingRules, Scope, Submission};

/// A form: its fields and its settings.
///
/// Implement it on a struct, then render the form with [`make`](Self::make) and
/// [`FormInstance::to_props`], and pass the props to an Inertia page that renders them with one
/// of the `@erag/inertia-forms` browser packages:
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::{Select, Submit, TextInput};
/// use erag_inertia_forms::prelude::*;
///
/// #[derive(Default)]
/// struct ContactForm;
///
/// impl Form for ContactForm {
///     fn fields(&self) -> Vec<Item> {
///         fields![
///             TextInput::make("name").required().max_length(50),
///             TextInput::make("email").email().required(),
///             Select::make("topic").options([("sales", "Sales"), ("support", "Support")]),
///             Submit::make("Send"),
///         ]
///     }
///
///     fn settings(&self) -> Settings {
///         Settings::new().url("/contact")
///     }
/// }
/// ```
pub trait Form: Send + Sync + 'static {
    /// The form's key: a short name, such as `onboarding`, that the remote select search and the
    /// wizard step check find the form by. The form's token holds only this key, so renaming or
    /// moving the struct keeps its token working. Keep the key when you rename the form.
    ///
    /// A form with a wizard or a remote select needs a key, unique among the forms you register
    /// with [`InertiaFormsServiceProvider::form`](crate::InertiaFormsServiceProvider::form): the
    /// application fails to boot when a registered form has no key or shares one. Other forms
    /// don't need one.
    ///
    /// ```
    /// # use erag_inertia_forms::fields;
    /// # use erag_inertia_forms::fields::TextInput;
    /// # use erag_inertia_forms::prelude::*;
    /// #[derive(Default)]
    /// struct OnboardingForm;
    ///
    /// impl Form for OnboardingForm {
    ///     const KEY: &str = "onboarding";
    ///
    ///     fn fields(&self) -> Vec<Item> {
    ///         fields![TextInput::make("name").required()]
    ///     }
    ///
    ///     fn settings(&self) -> Settings {
    ///         Settings::new().url("/onboarding").wizard(true)
    ///     }
    /// }
    /// ```
    const KEY: &'static str = "";

    /// The fields and fieldsets, in order. Fields outside a fieldset are grouped into fieldsets
    /// without a legend. Build the list with [`fields!`](crate::fields!).
    fn fields(&self) -> Vec<Item>;

    /// Where the form is sent, how, and how it behaves. Override a setting for one render on the
    /// [`FormInstance`].
    fn settings(&self) -> Settings {
        Settings::new()
    }

    /// Whether the request may see and send the form, such as when its user may create a post.
    /// A form that isn't authorized renders empty, or fails with a `403` when
    /// [`Config::throw_on_unauthorized`] is on, and its submissions, remote searches and wizard
    /// step checks fail with a `403`. Anyone may use the form unless you say otherwise:
    ///
    /// ```
    /// # use erag_inertia_forms::fields;
    /// # use erag_inertia_forms::fields::TextInput;
    /// # use erag_inertia_forms::prelude::*;
    /// use laravel::http::Request;
    ///
    /// # struct PostForm;
    /// impl Form for PostForm {
    ///     # fn fields(&self) -> Vec<Item> {
    ///     #     fields![TextInput::make("title")]
    ///     # }
    ///     async fn authorize(&self, request: &Request) -> laravel::Result<bool> {
    ///         request.authenticated().await
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error when the check can't run, such as when the user can't be loaded.
    fn authorize(&self, request: &Request) -> impl Future<Output = laravel::Result<bool>> + Send {
        let _ = request;
        std::future::ready(Ok(true))
    }

    /// Messages for the rules the fields make, keyed `field.rule`, such as `email.required`.
    /// `*` in a key matches any list position, as in `tags.*.max_length`. A key without a field
    /// applies the message to that rule on every field, and a key without a rule to every rule of
    /// that field. `:attribute` in a message is the field's label.
    ///
    /// The rules are named as the framework names them: `required`, `string`, `email`, `url`,
    /// `min_length`, `max_length`, `min_value`, `max_value`, `min_items`, `max_items`,
    /// `one_of`, `accepted`, `date`, `after_or_equal`, `before_or_equal`, `required_with`,
    /// `regex`, `file`, `image`, `extensions`, `max_kilobytes` and `prohibited`, and the
    /// package's own `array`, `numeric`, `boolean`, `distinct`, `date_format`, `size`, `link`,
    /// `has_entry` and `has_content`.
    ///
    /// ```
    /// # use erag_inertia_forms::fields;
    /// # use erag_inertia_forms::fields::TextInput;
    /// # use erag_inertia_forms::prelude::*;
    /// # struct SignupForm;
    /// impl Form for SignupForm {
    ///     # fn fields(&self) -> Vec<Item> {
    ///     #     fields![TextInput::make("email").email().required()]
    ///     # }
    ///     fn messages(&self) -> Vec<(String, String)> {
    ///         vec![("email.required".into(), "We need your :attribute.".into())]
    ///     }
    /// }
    /// ```
    fn messages(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// Names for fields in messages, keyed by field name, used instead of their labels. `*` in
    /// a key matches any list position.
    ///
    /// ```
    /// # use erag_inertia_forms::fields;
    /// # use erag_inertia_forms::fields::TextInput;
    /// # use erag_inertia_forms::prelude::*;
    /// # struct SignupForm;
    /// impl Form for SignupForm {
    ///     # fn fields(&self) -> Vec<Item> {
    ///     #     fields![TextInput::make("name").required()]
    ///     # }
    ///     fn attributes(&self) -> Vec<(String, String)> {
    ///         vec![("name".into(), "full name".into())]
    ///     }
    /// }
    /// ```
    fn attributes(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// The form, ready to bind values, change settings and render.
    #[must_use]
    fn make() -> FormInstance<Self>
    where
        Self: Default + Sized,
    {
        FormInstance::new(Self::default())
    }
}

/// Where a form is sent, how, and how it behaves in the browser.
///
/// ```
/// use erag_inertia_forms::Settings;
///
/// let settings = Settings::new().url("/onboarding").wizard(true).next_label("Next").accent("#e11d48");
/// ```
#[derive(Clone)]
pub struct Settings {
    action: Option<Action>,
    method: Option<Method>,
    scroll_to_first_error: bool,
    reset_on_success: bool,
    class: Option<String>,
    accent: Option<String>,
    wizard: bool,
    next_label: Option<String>,
    back_label: Option<String>,
}

/// Where a form is sent.
#[derive(Clone)]
enum Action {
    Url(String),
    Route(Arc<dyn Fn() -> laravel::Result<String> + Send + Sync>),
}

impl Settings {
    /// The default settings: sent with `POST`, scrolling to the first error.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            action: None,
            method: None,
            scroll_to_first_error: true,
            reset_on_success: false,
            class: None,
            accent: None,
            wizard: false,
            next_label: None,
            back_label: None,
        }
    }

    const fn settings_mut(&mut self) -> &mut Self {
        self
    }

    /// The URL the form is sent to, or `None` when it has no action.
    ///
    /// # Errors
    ///
    /// Fails when the action's route can't be built, such as a handler without a route.
    pub fn action(&self) -> laravel::Result<Option<String>> {
        match &self.action {
            None => Ok(None),
            Some(Action::Url(url)) => Ok(Some(url.clone())),
            Some(Action::Route(route)) => route().map(Some),
        }
    }

    /// The HTTP method in lower case, such as `post` or `put`.
    #[must_use]
    pub fn method_name(&self) -> String {
        self.method
            .as_ref()
            .map_or_else(|| "post".to_owned(), |method| method.as_str().to_lowercase())
    }

    /// Whether the form is a wizard.
    #[must_use]
    pub const fn is_wizard(&self) -> bool {
        self.wizard
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let action = match &self.action {
            None => None,
            Some(Action::Url(url)) => Some(url.as_str()),
            Some(Action::Route(_)) => Some("<route>"),
        };
        f.debug_struct("Settings")
            .field("action", &action)
            .field("method", &self.method)
            .field("scroll_to_first_error", &self.scroll_to_first_error)
            .field("reset_on_success", &self.reset_on_success)
            .field("class", &self.class)
            .field("accent", &self.accent)
            .field("wizard", &self.wizard)
            .field("next_label", &self.next_label)
            .field("back_label", &self.back_label)
            .finish()
    }
}

/// The setting methods [`Settings`] and [`FormInstance`] share.
macro_rules! setting_methods {
    () => {
        /// Sends the form to the route of a handler, such as `contacts::update` with the
        /// parameter `5`. The URL is built when the form renders.
        ///
        /// The form is sent with `POST` unless you set another method, such as
        /// [`put`](Self::put) for an update route.
        #[must_use]
        pub fn route<H, T, P>(mut self, handler: H, parameters: P) -> Self
        where
            H: RouteHandler<T> + Clone + Send + Sync + 'static,
            T: 'static,
            P: RouteParams + Clone + Send + Sync + 'static,
        {
            let route = move || laravel::url::route(handler.clone(), parameters.clone());
            self.settings_mut().action = Some(Action::Route(Arc::new(route)));
            self
        }

        /// Sends the form to a URL, such as `/contacts`.
        #[must_use]
        pub fn url(mut self, url: impl Into<String>) -> Self {
            self.settings_mut().action = Some(Action::Url(url.into()));
            self
        }

        /// The HTTP method the form is sent with. `POST` unless set.
        #[must_use]
        pub fn method(mut self, method: Method) -> Self {
            self.settings_mut().method = Some(method);
            self
        }

        /// Sends the form with `POST`.
        #[must_use]
        pub fn post(self) -> Self {
            self.method(Method::POST)
        }

        /// Sends the form with `PUT`.
        #[must_use]
        pub fn put(self) -> Self {
            self.method(Method::PUT)
        }

        /// Sends the form with `PATCH`.
        #[must_use]
        pub fn patch(self) -> Self {
            self.method(Method::PATCH)
        }

        /// Sends the form with `DELETE`.
        #[must_use]
        pub fn delete(self) -> Self {
            self.method(Method::DELETE)
        }

        /// Whether the page scrolls to the first invalid field when the form fails validation.
        /// On by default.
        #[must_use]
        pub fn scroll_to_first_error(mut self, scroll: bool) -> Self {
            self.settings_mut().scroll_to_first_error = scroll;
            self
        }

        /// Whether the form's values reset after it's sent successfully.
        #[must_use]
        pub fn reset_on_success(mut self, reset: bool) -> Self {
            self.settings_mut().reset_on_success = reset;
            self
        }

        /// Extra CSS classes for the form element.
        #[must_use]
        pub fn class(mut self, class: impl Into<String>) -> Self {
            self.settings_mut().class = Some(class.into());
            self
        }

        /// The accent color of buttons, focus rings and selected states, such as `#e11d48`.
        #[must_use]
        pub fn accent(mut self, color: impl Into<String>) -> Self {
            self.settings_mut().accent = Some(color.into());
            self
        }

        /// Shows one fieldset at a time as a step, with Back and Continue buttons. Continue
        /// checks the step's fields on the server before moving on, so give the form a
        /// [`KEY`](Form::KEY) and register it with
        /// [`InertiaFormsServiceProvider::form`](crate::InertiaFormsServiceProvider::form).
        #[must_use]
        pub fn wizard(mut self, wizard: bool) -> Self {
            self.settings_mut().wizard = wizard;
            self
        }

        /// The text of a wizard's Continue button. The browser package shows its own text
        /// unless set.
        #[must_use]
        pub fn next_label(mut self, label: impl Into<String>) -> Self {
            self.settings_mut().next_label = Some(label.into());
            self
        }

        /// The text of a wizard's Back button. The browser package shows its own text unless
        /// set.
        #[must_use]
        pub fn back_label(mut self, label: impl Into<String>) -> Self {
            self.settings_mut().back_label = Some(label.into());
            self
        }
    };
}

impl Settings {
    setting_methods!();
}

/// A form ready to render: bind a model's values, change its settings, then call
/// [`to_props`](Self::to_props).
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::TextInput;
/// use erag_inertia_forms::prelude::*;
/// use serde_json::json;
///
/// #[derive(Default)]
/// struct ProfileForm;
///
/// impl Form for ProfileForm {
///     fn fields(&self) -> Vec<Item> {
///         fields![TextInput::make("name"), TextInput::make("address.city")]
///     }
/// }
///
/// let form = ProfileForm::make().bind(&json!({"name": "Amit", "address": {"city": "Delhi"}}))?.url("/profile").put();
/// assert_eq!(form.data(), json!({"name": "Amit", "address": {"city": "Delhi"}}));
/// # Ok::<(), laravel::Error>(())
/// ```
pub struct FormInstance<F> {
    form: F,
    settings: Settings,
    bound: Option<Value>,
    authorized: bool,
}

impl<F: Form> FormInstance<F> {
    /// The form with the settings it declares.
    pub fn new(form: F) -> Self {
        let settings = form.settings();
        Self {
            form,
            settings,
            bound: None,
            authorized: true,
        }
    }

    const fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    setting_methods!();

    /// Fills the fields from a model, or anything that serializes to a JSON map. A field takes
    /// the value at its name, so `address.city` reads `{"address": {"city": …}}`.
    ///
    /// # Errors
    ///
    /// Fails when the model doesn't serialize.
    pub fn bind(mut self, model: &impl Serialize) -> laravel::Result<Self> {
        self.bound = Some(serde_json::to_value(model)?);
        Ok(self)
    }

    /// Keeps the form only when `allowed` is true, on top of [`Form::authorize`]. Use it for a
    /// decision made where the form is built, such as in the handler that renders it.
    #[must_use]
    pub const fn authorize(mut self, allowed: bool) -> Self {
        self.authorized = self.authorized && allowed;
        self
    }

    /// Whether the form may be shown and sent.
    ///
    /// # Errors
    ///
    /// Returns the error of [`Form::authorize`] when its check can't run.
    pub async fn is_authorized(&self, request: &Request) -> laravel::Result<bool> {
        Ok(self.authorized && self.form.authorize(request).await?)
    }

    /// The form.
    #[must_use]
    pub const fn form(&self) -> &F {
        &self.form
    }

    /// The settings, with the changes made on this instance.
    #[must_use]
    pub const fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The authorized fieldsets, with the fields outside a fieldset grouped into fieldsets
    /// without a legend.
    #[must_use]
    pub fn fieldsets(&self) -> Vec<Fieldset> {
        let mut fieldsets = Vec::new();
        let mut loose: Vec<Box<dyn Field>> = Vec::new();
        for item in self.form.fields() {
            match item {
                Item::Field(field) if field.base().is_authorized() => loose.push(field),
                Item::Fieldset(fieldset) if fieldset.is_authorized() => {
                    if !loose.is_empty() {
                        fieldsets.push(Fieldset::new().fields(std::mem::take(&mut loose)));
                    }
                    fieldsets.push(fieldset);
                }
                Item::Field(_) | Item::Fieldset(_) => {}
            }
        }
        if !loose.is_empty() {
            fieldsets.push(Fieldset::new().fields(loose));
        }
        fieldsets
    }

    /// The values the form starts with: each field's bound value, default, or empty value.
    #[must_use]
    pub fn data(&self) -> Value {
        data::map_or_empty_list(self.initial_data(&self.fieldsets()))
    }

    /// The form's [`KEY`](Form::KEY), encrypted, which lets the remote search and wizard
    /// endpoints build the form again.
    ///
    /// # Errors
    ///
    /// Fails when the form has no key, or when the application has no valid encryption key.
    pub fn token(&self) -> laravel::Result<String> {
        FormContext::of::<F>().token()
    }

    /// The props the browser packages render: the action, the method, the fieldsets with their
    /// fields, the starting values and the settings.
    ///
    /// # Errors
    ///
    /// Fails when the form isn't authorized and [`Config::throw_on_unauthorized`] is on, when the
    /// action's route can't be built, when a remote select's callback fails, when a wizard or
    /// remote select needs a token and the form has no [`KEY`](Form::KEY) or the application has
    /// no valid encryption key, or when the
    /// form uses an icon of [`Config::icons`] whose markup isn't plain SVG shapes
    /// ([`InvalidIcon`](crate::InvalidIcon)).
    pub async fn to_props(&self, request: &Request) -> laravel::Result<Value> {
        if !self.is_authorized(request).await? {
            if Config::current().throw_on_unauthorized {
                return Err(laravel::abort(403));
            }
            return Ok(json!({
                "action": null,
                "method": "post",
                "fieldsets": [],
                "data": [],
                "hasFiles": false,
                "scrollToFirstError": false,
                "resetOnSuccess": false,
                "class": null,
                "accent": null,
                "wizard": null,
            }));
        }

        let mut fieldsets = self.fieldsets();
        let data = self.initial_data(&fieldsets);
        let values = Value::Object(data.clone());
        let context = FormContext::of::<F>();
        for fieldset in &mut fieldsets {
            for field in fieldset.field_list_mut().filter(|field| field.has_value()) {
                let value = data::get(&values, field.base().name()).cloned().unwrap_or_default();
                field.prepare(&value, &context).await?;
            }
        }

        let settings = &self.settings;
        let wizard = if settings.wizard {
            json!({
                "nextLabel": settings.next_label,
                "backLabel": settings.back_label,
                "validateUrl": laravel::url::route(step_validations::store, ())?,
                "token": context.token()?,
            })
        } else {
            Value::Null
        };
        let has_files = fieldsets
            .iter()
            .flat_map(Fieldset::field_list)
            .any(|field| field.has_value() && field.has_files());
        let fieldsets: Vec<Value> = fieldsets
            .iter()
            .map(|fieldset| Value::Object(fieldset.schema()))
            .collect();
        fieldsets.iter().try_for_each(crate::icons::check_used)?;
        Ok(json!({
            "action": settings.action()?,
            "method": settings.method_name(),
            "fieldsets": fieldsets,
            "data": data::map_or_empty_list(data),
            "hasFiles": has_files,
            "scrollToFirstError": settings.scroll_to_first_error,
            "resetOnSuccess": settings.reset_on_success,
            "class": settings.class,
            "accent": settings.accent,
            "wizard": wizard,
        }))
    }

    /// The field with this name, if the form has it and it's authorized.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<Box<dyn Field>> {
        self.fieldsets()
            .into_iter()
            .flat_map(Fieldset::into_fields)
            .find(|field| field.has_value() && field.base().name() == name)
    }

    /// Whether a field sends files, so the browser sends the form as `multipart/form-data`.
    #[must_use]
    pub fn has_files(&self) -> bool {
        self.fieldsets()
            .iter()
            .flat_map(Fieldset::field_list)
            .any(|field| field.has_value() && field.has_files())
    }

    /// The rules for the submitted `data`: the rules of every field that's visible with these
    /// values, and the rule that a submit button's intent is one of the form's intents.
    #[must_use]
    pub fn rules(&self, data: &Value) -> FieldRules {
        rules_for(&self.fieldsets(), &self.state(data))
    }

    /// Validates a request against the fields that are visible with its values, and returns the
    /// valid values, each as its field returns it. Hidden and unknown fields are left out.
    ///
    /// Uploaded files are checked too, but aren't part of the returned values: read them with an
    /// input struct of your own, as in `let files: Uploads = request.validate().await?`.
    ///
    /// ```no_run
    /// # use erag_inertia_forms::fields;
    /// # use erag_inertia_forms::fields::TextInput;
    /// # use erag_inertia_forms::prelude::*;
    /// use laravel::http::{Redirect, Request};
    ///
    /// # #[derive(Default)]
    /// # struct ContactForm;
    /// # impl Form for ContactForm {
    /// #     fn fields(&self) -> Vec<Item> {
    /// #         fields![TextInput::make("name").required()]
    /// #     }
    /// # }
    /// pub async fn store(mut request: Request) -> laravel::Result<Redirect> {
    ///     let contact = ContactForm::make().validate(&mut request).await?;
    ///     // Save `contact`…
    ///     Ok(Redirect::back())
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError::Invalid`] with the errors of each failed field, or
    /// [`ValidationError::Failed`] with a `403` when the form isn't authorized. Propagate it with
    /// `?` for the framework's usual responses: a redirect back with the errors for an Inertia or
    /// browser request, and a `422` for a JSON request.
    pub async fn validate(&self, request: &mut Request) -> Result<Map<String, Value>, ValidationError> {
        if !self.is_authorized(request).await.map_err(ValidationError::Failed)? {
            return Err(unauthorized());
        }
        let input = request.parse::<Map<String, Value>>().map_err(ValidationError::Failed)?;
        let (fieldsets, input) = (self.fieldsets(), data::lists(Value::Object(input)));
        let (rules, checked) =
            rules_for(&fieldsets, &self.state(&input)).compile(&input, &self.form.messages(), &self.form.attributes());
        request.extensions_mut().insert(PendingRules::new(rules));
        request.validate::<Submission>().await?;
        Ok(Self::dehydrate(&fieldsets, checked.values(&input)))
    }

    /// Validates submitted values, as [`validate`](Self::validate) validates a request's.
    /// Without a request, it doesn't call [`Form::authorize`].
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError::Invalid`] with the errors of each failed field, or
    /// [`ValidationError::Failed`] with a `403` when the instance isn't
    /// [authorized](Self::authorize).
    pub async fn validate_input(&self, input: Map<String, Value>) -> Result<Map<String, Value>, ValidationError> {
        self.ensure_authorized()?;
        let (fieldsets, input) = (self.fieldsets(), data::lists(Value::Object(input)));
        let (rules, checked) =
            rules_for(&fieldsets, &self.state(&input)).compile(&input, &self.form.messages(), &self.form.attributes());
        rules.validate(input.as_object().unwrap_or(&Map::new())).await?;
        Ok(Self::dehydrate(&fieldsets, checked.values(&input)))
    }

    /// A wizard's steps for the submitted `data`: its visible fieldsets that have a field other
    /// than a submit button.
    #[must_use]
    pub fn wizard_steps(&self, data: &Value) -> Vec<Fieldset> {
        self.fieldsets()
            .into_iter()
            .filter(|fieldset| fieldset.is_visible_for(data) && fieldset.field_list().any(|field| !field.is_submit()))
            .collect()
    }

    /// Validates one wizard step, from 0, against the values submitted so far. Fields that send
    /// files wait for the final submit. A step the form doesn't have passes. The wizard endpoint
    /// calls it after [`Form::authorize`] allowed the request.
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError::Invalid`] with the errors of the step's fields, or
    /// [`ValidationError::Failed`] with a `403` when the instance isn't
    /// [authorized](Self::authorize).
    pub async fn validate_step(&self, step: usize, data: Map<String, Value>) -> Result<(), ValidationError> {
        self.ensure_authorized()?;
        let data = data::lists(Value::Object(data));
        let Some(fieldset) = self.wizard_steps(&data).into_iter().nth(step) else {
            return Ok(());
        };
        let state = self.state(&data);
        let texts = Config::current().translations;
        let mut rules = FieldRules::new();
        for field in fieldset
            .field_list()
            .filter(|field| field.has_value() && !field.has_files() && field.base().is_visible_for(&state))
        {
            let scope = Scope::new(field.base().name(), field.label_text(), &state, &texts);
            rules = rules.merge(field.validation(&scope));
        }
        let (rules, _) = rules.compile(&data, &self.form.messages(), &self.form.attributes());
        rules.validate(data.as_object().unwrap_or(&Map::new())).await
    }

    fn ensure_authorized(&self) -> Result<(), ValidationError> {
        if self.authorized { Ok(()) } else { Err(unauthorized()) }
    }

    /// The submitted values on top of the values the form starts with.
    fn state(&self, submitted: &Value) -> Value {
        let mut state = self.initial_data(&self.fieldsets());
        if let Value::Object(submitted) = submitted {
            state.extend(submitted.clone());
        }
        Value::Object(state)
    }

    /// The validated values with each field's value as the field returns it.
    fn dehydrate(fieldsets: &[Fieldset], mut validated: Map<String, Value>) -> Map<String, Value> {
        for field in fieldsets
            .iter()
            .flat_map(Fieldset::field_list)
            .filter(|field| field.has_value())
        {
            let name = field.base().name();
            if let Some(value) = data::get_in(&validated, name).cloned() {
                data::set(&mut validated, name, field.dehydrate(value));
            }
        }
        validated
    }

    fn initial_data(&self, fieldsets: &[Fieldset]) -> Map<String, Value> {
        let mut data = Map::new();
        for field in fieldsets
            .iter()
            .flat_map(Fieldset::field_list)
            .filter(|field| field.has_value())
        {
            let name = field.base().name();
            let value = match self.bound.as_ref().and_then(|bound| data::get(bound, name)) {
                Some(bound) => field.format_value(bound.clone()),
                None => field.initial_value(),
            };
            data::set(&mut data, name, value);
        }
        data
    }
}

/// The rules of the visible fields of `fieldsets` for `state`, and of the submit buttons' intents.
fn rules_for(fieldsets: &[Fieldset], state: &Value) -> FieldRules {
    let texts = Config::current().translations;
    let mut rules = FieldRules::new();
    for fieldset in fieldsets.iter().filter(|fieldset| fieldset.is_visible_for(state)) {
        for field in fieldset
            .field_list()
            .filter(|field| field.has_value() && field.base().is_visible_for(state))
        {
            let scope = Scope::new(field.base().name(), field.label_text(), state, &texts);
            rules = rules.merge(field.validation(&scope));
        }
    }

    let mut intents: Vec<(String, Vec<String>)> = Vec::new();
    for (key, value) in fieldsets
        .iter()
        .flat_map(Fieldset::field_list)
        .filter_map(Field::intent)
    {
        match intents.iter_mut().find(|(existing, _)| *existing == key) {
            Some((_, values)) if values.contains(&value) => {}
            Some((_, values)) => values.push(value),
            None => intents.push((key, vec![value])),
        }
    }
    for (key, values) in intents {
        rules = rules.merge(
            FieldRules::new()
                .nullable(&key)
                .rule(&key, "string", laravel::validation::Rule::string())
                .rule(&key, "one_of", laravel::validation::Rule::one_of(values)),
        );
    }
    rules
}

/// The error of a submission the form isn't authorized for.
fn unauthorized() -> ValidationError {
    ValidationError::Failed(laravel::abort_with(403, "This action is unauthorized."))
}

impl<F> fmt::Debug for FormInstance<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormInstance")
            .field("form", &type_name::<F>())
            .field("settings", &self.settings)
            .field("bound", &self.bound)
            .field("authorized", &self.authorized)
            .finish()
    }
}

/// What a field may need from its form while the form renders, such as the form's token. See
/// [`Field::prepare`].
#[derive(Debug)]
pub struct FormContext {
    form: &'static str,
    key: &'static str,
    token: OnceLock<String>,
}

impl FormContext {
    fn of<F: Form>() -> Self {
        Self {
            form: type_name::<F>(),
            key: F::KEY,
            token: OnceLock::new(),
        }
    }

    /// The form's [`KEY`](Form::KEY), encrypted, which lets the package's endpoints build the
    /// form again.
    ///
    /// # Errors
    ///
    /// Fails when the form has no key, or when the application has no valid encryption key.
    pub fn token(&self) -> laravel::Result<String> {
        if let Some(token) = self.token.get() {
            return Ok(token.clone());
        }
        if self.key.is_empty() {
            return Err(laravel::Error::msg(format!(
                "`{}` has a wizard or a remote select but no key: add `const KEY: &str = \"…\";` to its \
                 `impl Form`, and register it with `InertiaFormsServiceProvider::form`.",
                self.form
            )));
        }
        let token = laravel::crypt::encrypt_string(self.key)?;
        Ok(self.token.get_or_init(|| token).clone())
    }

    /// The URL of the remote select search endpoint.
    ///
    /// # Errors
    ///
    /// Fails when the package's service provider isn't registered.
    pub fn search_url(&self) -> laravel::Result<String> {
        laravel::url::route(remote_searches::store, ())
    }
}
